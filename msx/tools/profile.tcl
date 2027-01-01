# Dove va il tempo della ROM: legge il program counter a intervalli regolari e conta le funzioni.
#
#   python3 tools/symbols.py build/core/placed.o build/core.map > build/core.sym
#   ROM=core IN=3 OUT=4 FROM=2 LAST=10 openmsx ... -script tools/profile.tcl
#
# Con DETAIL=nome le funzioni che lo contengono si contano istruzione per istruzione.
# Scrive build/$ROM-profile.txt, dalla funzione più costosa.
set vsync off
set throttle off
set rom $::env(ROM)
set symbols {}
set map [open build/$rom.sym]
foreach line [split [read $map] "\n"] {
    if {[regexp {^([0-9A-F]{8}) (\S+)} $line -> address name]} {
        lappend symbols [list [expr 0x$address] $name $address]
    }
}
close $map
set symbols [lsort -integer -index 0 $symbols]
set starts [lmap symbol $symbols {lindex $symbol 0}]
array set hits {}
set samples 0
# Si conta solo fra i segnali IN e OUT (marks in src/msx.rs): dentro un passo, o un disegno.
set inside 0
proc watch {} {
    if {[reg A] == $::env(IN)} { set ::inside 1 }
    if {[reg A] == $::env(OUT)} { set ::inside 0 }
}
debug set_bp 0x[lindex [lsearch -inline -index 1 $symbols _mark] 2] {} watch
proc sample {} {
    after time 0.01711 sample
    if {!$::inside} return
    set pc [reg PC]
    if {$pc < 0x4000} { set name BIOS } else {
        set at [lsearch -bisect -integer $::starts $pc]
        set name [lindex $::symbols $at 1]
    }
    if {[info exists ::env(DETAIL)] && [string match "*$::env(DETAIL)*" $name]} {
        append name [format " +%04x" [expr {$pc - [lindex $::starts $at]}]]
    }
    incr ::hits($name)
    incr ::samples
}
proc finish {} {
    set file [open build/$::rom-profile.txt w]
    set rows {}
    foreach {name count} [array get ::hits] { lappend rows [list $count $name] }
    foreach row [lsort -integer -decreasing -index 0 $rows] {
        puts $file [format "%5.1f%% %s" [expr {100.0 * [lindex $row 0] / $::samples}] [lindex $row 1]]
    }
    close $file
    exit
}
after time $::env(FROM) { sample; after time $::env(LAST) finish }

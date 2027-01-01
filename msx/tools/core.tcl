# Lo script di openMSX di `make core-check` (msx/Makefile): la ROM gioca la partita di riferimento del core,
# e qui se ne scrivono l'impronta e quanto durano i passi, nel tempo della macchina emulata.
#
# CORE, nell'ambiente, è il nome della prova: core, con il V9968, o core-refused, su una macchina che non
# ce l'ha, dove la ROM deve fermarsi prima della partita con il suo messaggio.
#
# La ROM chiama mark(what) (game/src/start.s), con `what` in A: 1 e 2 intorno alla partita, 3 e 4 intorno a
# ogni passo, EEh dopo un panico. Un punto di arresto lì legge l'ora.
#
# Si lancia da msx/, dopo `make core`. Scrive build/shots/$CORE.png e build/$CORE.txt.

# Più in fretta che si può, e senza aspettare lo schermo del Mac, che può dormire.
set vsync off
set throttle off
set run $::env(CORE)

proc symbol {name} {
    set map [open build/core.map]
    set text [read $map]
    close $map
    if {![regexp "(\[0-9A-F\]{8})\\s+$name\\s" $text -> address]} {
        puts stderr "core.tcl: $name non è in build/core.map"
        exit 1
    }
    return 0x$address
}

set ::spans {}
set ::begun 0
set ::ended {}
set ::started 0
debug set_bp [symbol _mark] {} {
    switch [reg A] {
        1 { set ::started [machine_info time] }
        2 { set ::ended "played in [format %.1f [expr {[machine_info time] - $::started}]] s" }
        3 { set ::begun [machine_info time] }
        4 { lappend ::spans [expr {[machine_info time] - $::begun}] }
        238 { set ::ended "PANIC" }
    }
}

proc report {} {
    set file [open build/$::run.txt w]
    set id [expr {([debug read "VDP status regs" 1] >> 1) & 0x1F}]
    puts $file "$::run on [machine_info config_name], VDP ID $id, text mode [expr {([vdpreg 1] & 0x10) != 0}]"
    set ticks [llength $::spans]
    if {$::ended ne {}} {
        binary scan [debug read_block memory [symbol _RESULT] 4] iu value
        puts $file "fingerprint [format %08x $value], $ticks ticks, $::ended"
    } else {
        puts $file "no game: $ticks ticks"
    }
    if {$ticks} {
        set total 0.0
        set over 0
        foreach span $::spans {
            set total [expr {$total + $span}]
            if {$span > 1.0 / 60} { incr over }
        }
        set sorted [lsort -real $::spans]
        puts $file [format "a tick: mean %.2f ms, median %.2f ms, max %.1f ms; %d over a frame at 60 Hz" \
            [expr {1e3 * $total / $ticks}] [expr {1e3 * [lindex $sorted [expr {$ticks / 2}]]}] \
            [expr {1e3 * [lindex $sorted end]}] $over]
    }
    close $file
    screenshot -raw build/shots/$::run.png
    exit
}

# L'ultimo secondo alla velocità della macchina: a piena velocità openMSX salta dei quadri, e l'immagine
# ne mostrerebbe uno vecchio.
proc finish {} {
    set ::throttle on
    after time 1 report
}
proc poll {} { if {$::ended ne {}} finish else { after time 1 poll } }
if {$run eq "core-refused"} { after time 5 finish } else { after time 1 poll; after time 300 finish }

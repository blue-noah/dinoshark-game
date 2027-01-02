# Lo script di openMSX di `make game-check`: gioca una giornata intera e scrive che cosa ha visto.
#
# Nell'ambiente, RUN è il nome della prova e HARDER quante volte premere → nel titolo per alzare la
# difficoltà. DAY, se c'è, è la giornata da cui partire, da 0: le pari sono in spiaggia, le altre nel bosco.
# Con RUN=refused la macchina non ha il V9968, e la ROM deve fermarsi con un messaggio.
#
# Il gioco chiama mark(what) (game/src/start.s) a ogni momento importante, e pressed(held)
# (game/src/game.s) a ogni lettura dei comandi: un punto di arresto lì gli dà i tasti della prova.
#
# Si lancia da msx/, dopo `make game`. Scrive build/$RUN.txt e le immagini build/shots/$RUN-*.png.

# Più in fretta che si può, e senza aspettare lo schermo del Mac, che può dormire.
set vsync off
set throttle off
set run $::env(RUN)
set harder [expr {[info exists ::env(HARDER)] ? $::env(HARDER) : 0}]

set first [expr {[info exists ::env(DAY)] ? $::env(DAY) : 0}]

set map [open build/game.map]
set symbols [read $map]
close $map
proc symbol {name} {
    if {![regexp "(\[0-9A-F\]{8})\\s+$name\\s" $::symbols -> address]} {
        puts stderr "game.tcl: $name non è in build/game.map"
        exit 1
    }
    return 0x$address
}

set ::lines {}
proc say {line} { lappend ::lines $line }
proc finish {} {
    set file [open build/$::run.txt w]
    puts $file [join $::lines "\n"]
    close $file
    exit
}

set LEFT 1; set RIGHT 2; set JUMP 4; set MUTE 8; set BACK 16
# Il V9968 su una cartuccia è un secondo VDP: le immagini sono le sue.
after time 1 { catch { set ::videosource V9968 } }

set ::keys 0
set ::lowest 0xFFFF
set ::panic 0
set ::spans {}
array set ::seen {1 0 3 0 5 0 6 0 7 0}
debug set_bp [symbol _pressed] {} { reg A [expr {[reg A] | $::keys}] }
debug set_bp [symbol serve] {} { if {[reg SP] < $::lowest} { set ::lowest [reg SP] } }
debug set_bp [symbol _mark] {} {
    set what [reg A]
    incr ::seen($what)
    switch $what {
        3 { set ::begun [machine_info time] }
        4 { lappend ::spans [expr {[machine_info time] - $::begun}] }
        238 { say "PANICO"; finish }
    }
}

# Aspetta `seconds` del tempo della macchina, o finché `condition` è vera.
proc pause {seconds} { after time $seconds [info coroutine]; yield }
proc wait_for {condition limit} {
    set end [expr {[machine_info time] + $limit}]
    while {![uplevel #0 [list expr $condition]]} {
        if {[machine_info time] > $end} { say "MAI: $condition"; finish }
        pause 0.05
    }
}
proc tap {key} { set ::keys $key; pause 0.15; set ::keys 0; pause 0.15 }
# A piena velocità openMSX salta dei quadri: l'immagine si prende alla velocità della macchina.
proc shot {name} {
    set ::throttle on
    pause 0.4
    screenshot -raw build/shots/$::run-$name.png
    set ::throttle off
}
# Che cosa suona la musica del giorno, e quante note comincia la melodia in `seconds`.
set ::fm [lindex [lsearch -all -inline [debug list] "*MSX-MUSIC regs"] 0]
proc melody {seconds} {
    set notes 0
    set before 0
    for {set at 0} {$at < $seconds} {set at [expr {$at + 0.01}]} {
        if {$::fm ne ""} {
            set now [expr {[debug read $::fm 0x20] >> 4 & 1}]
        } else {
            set now [expr {([debug read "PSG regs" 8] & 15) > 0}]
        }
        if {$now && !$before} { incr notes }
        set before $now
        pause 0.01
    }
    return "$notes note, [expr {$::fm ne "" ? "FM" : "PSG"}]"
}
# Il volume più alto dei tre canali in `seconds`.
proc loudest {seconds} {
    set top 0
    for {set at 0} {$at < $seconds} {set at [expr {$at + 0.02}]} {
        foreach register {8 9 10} {
            set volume [expr {[debug read "PSG regs" $register] & 15}]
            if {$volume > $top} { set top $volume }
        }
        pause 0.02
    }
    return $top
}

proc day {} {
    wait_for {$::seen(5) == 1} 30
    shot title
    say "titolo: volume [loudest 2]"
    tap $::MUTE
    pause 0.2
    say "muto: volume [loudest 2]"
    shot muted
    tap $::MUTE
    for {set n 0} {$n < $::harder} {incr n} { tap $::RIGHT }
    shot level
    debug write memory [symbol _DAYS] $::first
    tap $::JUMP
    wait_for {$::seen(1) == 1} 20
    set started [machine_info time]
    shot morning
    say "musica: [melody 6]"
    tap $::MUTE
    say "musica muta: [melody 2]"
    tap $::MUTE
    # A destra, con un salto ogni tanto: così supera tutto. A volte anche il letto: dopo un minuto torna
    # indietro camminando.
    set ticks 0
    set loud 0
    while {$::seen(7) == 0 && [machine_info time] - $started < 240} {
        if {[machine_info time] - $started > 60} {
            set ::keys $::LEFT
            pause 3
            set ::keys $::RIGHT
            pause 3
        }
        set ::keys [expr {$::RIGHT | $::JUMP}]
        set volume [loudest 0.45]
        if {$volume > $loud} { set loud $volume }
        set ::keys $::RIGHT
        pause 0.35
        if {$ticks == 0 && [machine_info time] - $started > 6} { shot walk; set ticks 1 }
    }
    set lasted [expr {[machine_info time] - $started}]
    set ::keys 0
    if {$::seen(7) == 0} { shot lost; say "MAI A LETTO"; finish }
    shot evening
    set total 0.0
    foreach span $::spans { set total [expr {$total + $span}] }
    say [format "a letto: volume %d, %.1f passi/s, %.1f quadri/s, un passo %.1f ms, al più %.0f" $loud \
        [expr {$::seen(3) / $lasted}] [expr {$::seen(6) / $lasted}] [expr {1e3 * $total / [llength $::spans]}] \
        [expr {1e3 * [lindex [lsort -real $::spans] end]}]]
    say "pila: [expr {$::lowest - [symbol s__HEAP]}] byte mai usati"
    pause 1.5
    tap $::JUMP
    wait_for {$::seen(1) == 2} 20
    say "domani: [melody 4]"
    shot tomorrow
    pause 1
    tap $::BACK
    wait_for {$::seen(5) == 2} 20
    say "di nuovo il titolo"
    finish
}
proc refused {} {
    pause 8
    shot message
    say "modo testo [expr {([vdpreg 1] & 0x10) != 0}], titoli $::seen(5)"
    finish
}
after time 0.1 { coroutine player [expr {$::run eq "refused" ? "refused" : "day"}] }

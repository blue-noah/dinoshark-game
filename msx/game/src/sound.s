; Le note di sound.rs sui tre canali del PSG, un quadro per volta, dall'interruzione (game.s), e la musica del
; giorno (ADR 0087).
;
; Una nota (Note, 9 byte): il periodo in sedicesimi, quanto cambia a ogni quadro, il volume in 256esimi,
; quanto cala, e quanti quadri dura. 0 quadri è la fine della lista; 255 torna indietro di `periodo` byte.

	.module sound
	.globl	_MUTED

RDSLT	= 0x000C		; legge (HL) nello slot A
WRSLT	= 0x0014		; scrive E in (HL) nello slot A
EXPTBL	= 0xFCC1		; per ogni slot primario: il bit 7 se è espanso
FM	= 1			; che cosa suona la musica: lo YM2413, due canali del PSG, o niente
PSG	= 2

	.area	_BSS
; Di ogni canale: la prossima nota (2), i quadri che mancano (1), poi periodo, variazione, volume e calo.
CHANNEL	= 11
channels:
	.ds	3 * CHANNEL
fm_found:			; 1 se c'è l'MSX-MUSIC
	.ds	1
tune_kind:
	.ds	1
tune_bank:			; il banco della lista, dove comincia e la prossima riga
	.ds	1
tune_first:
	.ds	2
tune_next:
	.ds	2
tune_wait:			; i quadri che mancano
	.ds	1
tune_lower:			; quanto la abbassa un suono del gioco; 255 se è tutto spento
	.ds	1
tune_volumes:			; i volumi interi, per canale
	.ds	6

	.area	_CODE

; void sound_play(uint8_t channel, const Note *notes): dal prossimo quadro; con 0 il canale tace.
_sound_play::
	ld	hl, #channels - CHANNEL
	ld	bc, #CHANNEL
	inc	a
1$:	add	hl, bc
	dec	a
	jr	nz, 1$
	di
	ld	(hl), e
	inc	hl
	ld	(hl), d
	inc	hl
	ld	(hl), a			; 0 quadri: comincia subito
	ei
	ret

; Il registro A del PSG prende E.
	.macro	psg
	out	(0xA0), a
	ld	a, e
	out	(0xA1), a
	.endm

; void sound_start(void): i tre canali suonano note e niente rumore.
_sound_start::
	di
	ld	e, #0xB8
	ld	a, #7
	psg
	ei
	ret

sound_step::
	ld	ix, #channels
	ld	b, #0			; il canale
channel:
	ld	a, 2(ix)
	or	a
	jr	nz, play
	ld	l, 0(ix)
	ld	h, 1(ix)
	ld	a, h
	or	a, l
	jr	z, silent
next:
	push	hl
	ld	de, #8
	add	hl, de
	ld	a, (hl)
	pop	hl
	or	a
	jr	z, ended
	inc	a
	jr	nz, load
	ld	e, (hl)			; da capo
	inc	hl
	ld	d, (hl)
	dec	hl
	or	a
	sbc	hl, de
	jr	next
ended:
	ld	0(ix), a
	ld	1(ix), a
silent:
	ld	a, b			; dove suona la musica del giorno il volume è suo
	cp	#2
	jr	nc, 1$
	ld	a, (tune_kind)
	cp	#PSG
	jr	z, skip
1$:	ld	e, #0
	jp	loud
load:
	dec	a
	ld	2(ix), a
	push	bc
	push	ix
	pop	de
	inc	de
	inc	de
	inc	de
	ld	bc, #8
	ldir
	pop	bc
	inc	hl
	ld	0(ix), l
	ld	1(ix), h
play:
	dec	2(ix)
	ld	l, 3(ix)
	ld	h, 4(ix)
	ld	e, 5(ix)
	ld	d, 6(ix)
	ex	de, hl
	add	hl, de
	ld	3(ix), l
	ld	4(ix), h
	.rept	4
	srl	d
	rr	e
	.endm
	ld	a, b			; il periodo, registri 2n e 2n + 1
	add	a, a
	ld	c, a
	psg
	ld	e, d
	ld	a, c
	inc	a
	psg
	ld	l, 7(ix)
	ld	h, 8(ix)
	ld	a, (_MUTED)
	or	a
	ld	a, #0
	jr	nz, 1$
	ld	a, h
1$:	ld	c, a
	ld	e, 9(ix)
	ld	d, 10(ix)
	or	a
	sbc	hl, de
	ld	7(ix), l
	ld	8(ix), h
	ld	e, c
loud:
	ld	a, b			; il volume, registro 8 + n
	add	a, #8
	psg
skip:
	ld	de, #CHANNEL
	add	ix, de
	inc	b
	ld	a, b
	cp	#3
	jp	nz, channel
	ret

; La musica del giorno: una lista di registri per lo YM2413 o per il PSG, che scrive artgen/src/music.rs.
; Un byte sotto 80h è un registro, e dopo c'è il suo valore; gli altri sono quadri da aspettare, più 80h;
; 255 torna all'inizio.

; Il registro B dello YM2413 prende C: dopo il registro vuole 12 cicli, e dopo il valore 84, che passano
; anche grazie a chi chiama. Conserva tutto tranne A.
fm_out:
	ld	a, b
	out	(0x7C), a
	ld	a, c
	nop
	out	(0x7D), a
	ex	(sp), hl
	ex	(sp), hl
	ret

; Tace lo YM2413: nessun tasto premuto e niente batteria.
fm_quiet:
	ld	bc, #0x2000
1$:	call	fm_out
	inc	b
	ld	a, b
	cp	#0x26
	jr	nz, 1$
	ld	bc, #0x0E20
	jr	fm_out

; void tune_play(uint8_t bank, uint16_t list): comincia la musica, piano; con il banco 0 smette.
_tune_play::
	di
	ld	(tune_bank), a
	ld	(tune_first), de
	ld	(tune_next), de
	ld	c, a
	ld	a, (tune_kind)
	cp	#FM
	push	bc
	call	z, fm_quiet
	pop	bc
	ld	a, c
	or	a
	jr	z, 1$
	ld	hl, #tune_volumes
	ld	(hl), #0
	ld	de, #tune_volumes + 1
	ld	bc, #5
	ldir
	ld	a, #1
	ld	(tune_wait), a
	xor	a
	ld	(tune_lower), a
	ld	a, (fm_found)
	or	a
	ld	a, #FM
	jr	nz, 1$
	ld	a, #PSG
1$:	ld	(tune_kind), a
	ei
	ret

; Un quadro della musica. Lascia in pagina 2 il banco della lista.
tune_step::
	ld	a, (tune_kind)
	or	a
	ret	z
	ld	c, #255
	ld	a, (_MUTED)
	or	a
	jr	nz, 1$
	ld	hl, #channels + 2 * CHANNEL
	ld	c, a
	ld	a, (hl)			; il canale dei suoni ha una nota, o ne aspetta una?
	inc	hl
	or	a, (hl)
	inc	hl
	or	a, (hl)
	jr	z, 1$
	ld	c, #2
1$:	ld	hl, #tune_lower
	ld	a, (hl)
	cp	c
	call	nz, tune_change
	ld	a, (tune_bank)
	ld	(0x7000), a
	ld	hl, #tune_wait
	dec	(hl)
	ret	nz
	ld	hl, (tune_next)
line:
	ld	a, (hl)
	inc	hl
	or	a
	jp	m, 2$
	ld	b, a
	ld	c, (hl)
	inc	hl
	call	tune_out
	jr	line
2$:	inc	a
	jr	nz, 3$
	ld	hl, (tune_first)
	jr	line
3$:	sub	a, #0x81
	ld	(tune_wait), a
	ld	(tune_next), hl
	ret

; Il volume cambia per tutti i canali: un suono è cominciato o finito, o qualcuno ha spento tutto.
tune_change:
	ld	(hl), c
	ld	a, (tune_kind)
	cp	#FM
	ld	d, #0x36		; il primo registro dopo i volumi, e il primo volume
	ld	b, #0x30
	jr	z, 1$
	ld	d, #10
	ld	b, #8
	jr	2$
1$:	ld	a, c
	inc	a
	jp	z, fm_quiet
2$:	ld	hl, #tune_volumes
3$:	ld	c, (hl)
	inc	hl
	call	volume_out
	inc	b
	ld	a, b
	cp	d
	jr	nz, 3$
	ret

; Il registro B della musica prende C. Conserva HL e DE.
tune_out:
	ld	a, (tune_kind)
	cp	#FM
	ld	a, b
	jr	z, fm_register
	cp	#8			; PSG: le altezze passano, i volumi no
	jr	nc, keep
psg_out:
	out	(0xA0), a
	ld	a, c
	out	(0xA1), a
	ret
fm_register:
	cp	#0x36
	jr	nc, 3$
	cp	#0x30
	jr	nc, keep
	ld	a, (tune_lower)
	inc	a
	jr	nz, 3$
	ld	a, b			; spento: nessun tasto, e niente batteria
	cp	#0x0E
	jr	nz, 2$
	ld	c, #0x20
2$:	cp	#0x20
	jr	c, 3$
	res	4, c
3$:	jp	fm_out

; Il volume intero si ricorda, e poi si suona quello giusto.
keep:
	push	hl
	and	#7
	add	a, #<tune_volumes
	ld	l, a
	ld	a, #0
	adc	a, #>tune_volumes
	ld	h, a
	ld	(hl), c
	pop	hl
; Il registro B prende il volume C, abbassato se serve. Conserva B, HL e DE.
volume_out:
	ld	a, (tune_kind)
	cp	#FM
	jr	z, 2$
	push	hl
	ld	hl, #tune_lower
	ld	a, c
	sub	a, (hl)
	pop	hl
	jr	nc, 1$
	xor	a
1$:	ld	c, a
	ld	a, b
	jr	psg_out
2$:	ld	a, (tune_lower)
	inc	a
	jp	z, fm_out		; spento: i tasti sono già su
	dec	a			; qui i passi sono di attenuazione
	add	a, c
	ld	c, a
	jp	fm_out

; uint8_t fm_find(void): 1 se c'è. Cerca l'MSX-MUSIC in tutti gli slot dal suo nome, "OPLL" a 401Ch. Quello interno ha prima
; "APRL"; una cartuccia va accesa con il bit 0 di 7FF6h.
_fm_find::
	push	ix
	push	iy
	ld	e, #0			; bit 1-0 lo slot primario, bit 3-2 il secondario
1$:	ld	a, e
	and	#3
	ld	c, a
	ld	b, #0
	ld	hl, #EXPTBL
	add	hl, bc
	ld	a, (hl)
	and	#0x80
	jr	nz, 2$
	ld	a, e			; non espanso: un giro solo
	cp	#4
	jr	nc, 5$
	xor	a
2$:	or	a, e
	ld	d, a
	ld	hl, #0x401C
	ld	bc, #opll
3$:	call	slot_read
	ld	l, a
	ld	a, (bc)
	cp	l
	jr	nz, 5$
	inc	bc
	ld	a, c
	sub	a, #<opll
	add	a, #0x1C
	ld	l, a
	cp	#0x20
	jr	nz, 3$
	ld	l, #0x18
	call	slot_read
	cp	#0x41			; "A"
	jr	z, 4$
	ld	hl, #0x7FF6
	call	slot_read
	or	#1
	ld	e, a
	ld	a, d
	call	WRSLT
4$:	ld	a, #1
	ld	(fm_found), a
	jr	6$
5$:	inc	e
	bit	4, e
	jr	z, 1$
	xor	a
6$:	pop	iy
	pop	ix
	ret

; A = (HL) nello slot D. Conserva gli altri.
slot_read:
	push	bc
	push	de
	push	hl
	ld	a, d
	call	RDSLT
	pop	hl
	pop	de
	pop	bc
	ret
opll:
	.ascii	"OPLL"

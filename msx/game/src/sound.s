; Le note di sound.rs sui tre canali del PSG, un quadro per volta, dall'interruzione (game.s).
;
; Una nota (Note, 9 byte): il periodo in sedicesimi, quanto cambia a ogni quadro, il volume in 256esimi,
; quanto cala, e quanti quadri dura. 0 quadri è la fine della lista; 255 torna indietro di `periodo` byte.

	.module sound
	.globl	_MUTED

	.area	_BSS
; Di ogni canale: la prossima nota (2), i quadri che mancano (1), poi periodo, variazione, volume e calo.
CHANNEL	= 11
channels:
	.ds	3 * CHANNEL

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
	ld	e, #0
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
	ld	de, #CHANNEL
	add	ix, de
	inc	b
	ld	a, b
	cp	#3
	jp	nz, channel
	ret

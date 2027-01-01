; Gli sprite di un disegno, per cast.rs: un disegno ne usa da due a sei, e in un quadro sono una trentina.

	.module cast
	.globl	_CAST_AT		; dove va il prossimo sprite nella lista
	.globl	_CAST_LEFT		; i dati di cast_put: il numero di sprite che ci stanno ancora,
	.globl	_CAST_X			; l'angolo in alto a sinistra, con la riga prima,
	.globl	_CAST_Y
	.globl	_CAST_TURN		; la larghezza del disegno meno 16 se si gira a sinistra, o 255,
	.globl	_CAST_LOOK		; e l'attributo dei colori, già con il verso

	.area	_BSS
across:
	.ds	2

	.area	_CODE

; void cast_put(const Piece *pieces, uint16_t count). Un pezzo sono 5 byte: sinistra, alto, misura, foglio e
; casella. Uno sprite sono 8: Y, misura e Y alta, altezza, colori, X, foglio e X alta, larghezza, casella.
_cast_put::
	ld	b, e			; quanti
	ld	de, (_CAST_AT)
piece:
	push	bc
	push	hl
	ld	a, (_CAST_TURN)
	ld	c, (hl)
	inc	hl
	cp	#255
	jr	z, 1$
	sub	a, c
	ld	c, a
1$:	ld	b, #0
	push	hl
	ld	hl, (_CAST_X)
	add	hl, bc
	ld	(across), hl
	ld	a, h			; fuori a sinistra o a destra
	or	a
	jr	z, 2$
	inc	a
	jr	nz, out
	ld	a, l
	cp	#0xF1
	jr	c, out
2$:	pop	hl
	ld	c, (hl)
	inc	hl
	push	hl
	ld	hl, (_CAST_Y)
	add	hl, bc
	ld	c, l
	ld	a, h
	pop	hl
	or	a
	jr	nz, 3$			; comincia sopra lo schermo
	ld	a, c
	cp	#212			; sotto: la Y 216 chiuderebbe la lista
	jr	nc, next
	xor	a
3$:	and	a, #3
	ld	b, a
	ld	a, (_CAST_LEFT)
	or	a
	jr	z, next
	dec	a
	ld	(_CAST_LEFT), a
	ld	a, c
	ld	(de), a
	inc	de
	ld	a, (hl)
	or	a, b
	ld	(de), a
	inc	de
	ld	a, (hl)			; 40h per 32 righe, 0 per 16
	inc	hl
	rrca
	rrca
	add	a, #16
	ld	(de), a
	inc	de
	ld	a, (_CAST_LOOK)
	ld	(de), a
	inc	de
	ld	bc, (across)
	ld	a, c
	ld	(de), a
	inc	de
	ld	a, b
	and	a, #3
	or	a, (hl)
	inc	hl
	ld	(de), a
	inc	de
	ld	a, #16
	ld	(de), a
	inc	de
	ld	a, (hl)
	ld	(de), a
	inc	de
next:
	pop	hl
	ld	bc, #5
	add	hl, bc
	pop	bc
	djnz	piece
	ld	(_CAST_AT), de
	ret
out:
	pop	hl
	jr	next

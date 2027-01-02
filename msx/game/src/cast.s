; Gli sprite di un disegno, per cast.rs, letti dal banco dei quadri (msx/artgen). Collegato in pagina 1, perché
; cambia il banco della pagina 2: un disegno ne usa da due a sei, e in un quadro sono una trentina.

	.module cast
	.globl	_CAST_AT		; dove va il prossimo sprite nella lista
	.globl	_CAST_LEFT		; i dati di cast_put: il numero di sprite che ci stanno ancora,
	.globl	_CAST_X			; l'angolo in alto a sinistra, con la riga prima,
	.globl	_CAST_Y
	.globl	_CAST_TURN		; la larghezza del disegno meno 16 se si gira a sinistra, o 255,
	.globl	_CAST_LOOK		; e l'attributo dei colori, già con il verso
	.globl	_CAST_BANK		; il banco dei quadri di questo posto
	.globl	code_bank

	.area	_BSS
across:
	.ds	2

	.area	_CODE

; void cast_put(uint8_t frame). In cima al banco ci sono 4 byte per quadro: l'indirizzo dei pezzi, quanti sono e
; uno zero. Come per far_call, code_bank dice all'interruzione che banco rimettere. Un pezzo sono 5 byte: sinistra, alto, misura, foglio e
; casella. Uno sprite sono 8: Y, misura e Y alta, altezza, colori, X, foglio e X alta, larghezza, casella.
_cast_put::
	ld	l, a
	ld	a, (_CAST_BANK)
	ld	(code_bank), a
	ld	(0x7000), a
	ld	h, #0x20
	add	hl, hl
	add	hl, hl			; 8000h + 4 * frame
	ld	e, (hl)
	inc	hl
	ld	d, (hl)
	inc	hl
	ld	b, (hl)			; quanti
	ex	de, hl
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
	ld	a, #1
	ld	(code_bank), a
	ld	(0x7000), a
	ret
out:
	pop	hl
	jr	next

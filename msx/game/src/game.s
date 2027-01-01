; Ciò che al gioco serve in assembly: i trasferimenti verso il V9968, la tastiera, il joystick e
; l'interruzione di ogni quadro. Collegato dopo start.s, così sta in pagina 1: rom_out cambia il banco della
; pagina 2. Viene da HiraHira (msx/hirahira-msx/src/game.s), tranne l'interruzione.
;
; Chi parla col VDP, con il PSG o con la tastiera lo fa con le interruzioni spente, perché anche il gestore
; del BIOS e il nostro ci parlano, e poi le riaccende; rom_source le spegne e rom_out le riaccende.

	.module game
	.globl	_VDP_PORT		; la prima porta del V9968 (vdp.rs)
	.globl	_HIDDEN_TABLE		; la tabella degli sprite che non si vede, byte alto
	.globl	_READY			; se è pronta, con lo scorrimento che le sta accanto
	.globl	_SCROLL
	.globl	_FRAMES
	.globl	code_bank
	.globl	sound_step
	.globl	tune_step

	.area	_BSS
rom_bank:
	.ds	1
rom_port:
	.ds	1
next_hook:
	.ds	5			; ciò che c'era nell'aggancio prima di noi

	.area	_CODE

; void rom_source(uint8_t bank, uint8_t port)
_rom_source::
	di
	ld	(rom_bank), a
	ld	a, l
	ld	(rom_port), a
	ret

; Manda B byte, o 256, da HL alla porta C: un multiplo di 16.
	.macro	out16	?again
again:
	.rept	16
	outi
	.endm
	jp	nz, again
	.endm

; void rom_out(uint16_t address, uint16_t length): dal banco della ROM alla porta. L'indirizzo è un
; multiplo di 256, perciò un banco finisce alla fine di un blocco. La lunghezza 0 vale 65536.
_rom_out::
	ld	a, (rom_bank)
	ld	(0x7000), a
	ld	a, (rom_port)
	ld	c, a
	ld	a, d
	or	a, e
	jr	z, 4$
1$:	ld	a, d
	or	a
	jr	z, 2$
4$:	ld	b, #0
	out16
	dec	d
	ld	a, h
	cp	#0xC0
	jr	nz, 1$
	ld	h, #0x80
	ld	a, (rom_bank)
	inc	a
	ld	(rom_bank), a
	ld	(0x7000), a
	jr	1$
2$:	ld	a, e
	or	a
	jr	z, 3$
	ld	b, a
	otir
3$:	ld	a, (code_bank)
	ld	(0x7000), a
	ei
	ret

; void rom_read(uint16_t address, uint8_t *to): 32 byte della ROM, dal banco di rom_source.
_rom_read::
	ld	a, (rom_bank)
	ld	(0x7000), a
	ld	bc, #32
	ldir
	ld	a, (code_bank)
	ld	(0x7000), a
	ei
	ret

; uint8_t command_ready(void): se il motore dei comandi è fermo (S#2, bit 0).
_command_ready::
	ld	a, (_VDP_PORT)
	inc	a
	ld	c, a
	di
	ld	a, #2
	out	(c), a
	ld	a, #0x80 + 15
	out	(c), a
	in	l, (c)
	xor	a			; S#0 per il BIOS
	out	(c), a
	ld	a, #0x80 + 15
	out	(c), a
	ei
	ld	a, l
	cpl
	and	a, #1
	ret

; void command(const uint8_t *registers): i 15 byte di R#32-R#46. Il motore deve essere fermo.
_command::
	ld	a, (_VDP_PORT)
	inc	a
	ld	c, a
	di
	ld	a, #32			; R#17: da R#32, uno dopo l'altro
	out	(c), a
	ld	a, #0x80 + 17
	out	(c), a
	inc	c
	inc	c			; la porta dei registri
	ld	b, #15
	otir
	ei
	ret

; void sprites_out(const uint8_t *attributes, uint16_t length): nella tabella nascosta.
_sprites_out::
	ld	a, (_VDP_PORT)
	inc	a
	ld	c, a
	di
	ld	a, #0x2C000 >> 14
	out	(c), a
	ld	a, #0x80 + 14
	out	(c), a
	xor	a
	out	(c), a
	ld	a, (_HIDDEN_TABLE)
	out	(c), a
	dec	c			; la porta della VRAM
	ld	a, e
	and	a, #0x0F
	jr	z, 1$
	ld	b, a			; prima i byte oltre un multiplo di 16
	otir
1$:	ld	a, e
	and	a, #0xF0
	jr	z, 2$
	ld	b, a
	out16
2$:	ld	a, d
	or	a
	jr	z, 4$
3$:	ld	b, #0
	out16
	dec	d
	jr	nz, 3$
4$:	ei
	ret

; uint8_t key_row(uint8_t row)
_key_row::
	ld	c, a
	di
	in	a, (0xAA)
	and	a, #0xF0
	or	a, c
	out	(0xAA), a
	in	a, (0xA9)
	ei
	ret

; uint8_t joystick(void): la porta 1, dal registro 14 del PSG.
_joystick::
	di
	ld	a, #15
	out	(0xA0), a
	in	a, (0xA2)
	and	a, #0xBF
	or	a, #0x03		; i contatti dei pulsanti alti, per leggerli
	out	(0xA1), a
	ld	a, #14
	out	(0xA0), a
	in	a, (0xA2)
	ei
	ret

; uint8_t pressed(uint8_t buttons): gli script di openMSX si fermano qui e possono cambiare A.
_pressed::
	ret

; void halt(void)
_halt::
	ei
	halt
	ret

; void serve_frames(uint16_t hook): mette la nostra routine nell'aggancio del BIOS `hook`: H.TIMI se il V9968
; è il VDP della macchina, H.KEYI se sta su una cartuccia, perché il BIOS serve solo i quadri del suo.
_serve_frames::
	di
	push	hl
	ld	de, #next_hook
	ld	bc, #5
	ldir
	pop	hl
	ld	de, #from_timi
	ld	a, l
	cp	#0x9F			; H.TIMI
	jr	z, 1$
	ld	de, #from_keyi
1$:	ld	(hl), #0xC3		; JP
	inc	hl
	ld	(hl), e
	inc	hl
	ld	(hl), d
	ret

; Da H.KEYI, a ogni interruzione: è nostra se il V9968 dice che è cominciato un quadro. Il BIOS ha già salvato
; i registri.
from_keyi:
	ld	a, (_VDP_PORT)
	add	a, #4
	ld	c, a
	in	a, (c)
	and	a, #1
	jp	z, next_hook
	out	(c), a
	call	serve
	jp	next_hook

; Da H.TIMI, a ogni quadro: A ha S#0, che il BIOS vuole indietro.
from_timi:
	push	af
	call	serve
	pop	af
	jp	next_hook

; Un quadro: mostra gli sprite e lo scorrimento pronti, insieme, e fa andare avanti il suono.
serve::
	ld	hl, #_FRAMES
	inc	(hl)
	ld	a, (_READY)
	or	a
	jr	z, 2$
	ld	a, (_VDP_PORT)
	inc	a
	ld	c, a
	ld	a, #2			; S#2, bit 6: il pennello è fuori dall'immagine
	out	(c), a
	ld	a, #0x80 + 15
	out	(c), a
	in	b, (c)
	xor	a
	out	(c), a
	ld	a, #0x80 + 15
	out	(c), a
	bit	6, b
	jr	z, 2$			; un'interruzione in ritardo: al prossimo quadro
	xor	a
	ld	(_READY), a
	ld	a, (_HIDDEN_TABLE)
	ld	d, #0xF7		; R#5 per 2FA00h
	cp	#0x7A
	jr	z, 1$
	ld	d, #0xFF		; e per 2FE00h
1$:	xor	a, #0x7A ^ 0x7E
	ld	(_HIDDEN_TABLE), a
	out	(c), d
	ld	a, #0x80 + 5
	out	(c), a
	ld	hl, #_SCROLL
	ld	a, (hl)
	out	(c), a
	ld	a, #0x80 + 23
	out	(c), a
	inc	hl
	ld	a, (hl)
	out	(c), a
	ld	a, #0x80 + 26
	out	(c), a
	inc	hl
	ld	a, (hl)
	out	(c), a
	ld	a, #0x80 + 27
	out	(c), a
2$:	ld	a, #1			; le note stanno nei primi banchi, e sotto può esserci un altro
	ld	(0x7000), a
	call	sound_step
	call	tune_step
	ld	a, (code_bank)
	ld	(0x7000), a
	ret

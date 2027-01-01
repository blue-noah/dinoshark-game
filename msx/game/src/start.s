; L'avvio della ROM: l'intestazione della cartuccia, lo slot della pagina 2, le variabili; poi le porte e
; le chiamate del BIOS che servono a Rust. Viene da HiraHira (msx/hirahira-msx/src/start.s).
;
; La ROM è una MegaROM ASCII16. Il codice riempie il banco 0, in pagina 1 (0x4000-0x7FFF), e il banco 1,
; in pagina 2 (0x8000-0xBFFF). Il BIOS chiama INIT con la pagina 1 già sul nostro slot: con ENASLT ci
; mettiamo anche la 2. Il codice che non ci sta prosegue nella RAM della pagina 3, da 0xC000 alle
; variabili: la ROM lo tiene nel banco RAM_BANK e all'avvio lo si copia. Il banco FAR_BANK è il codice
; lontano, che gira di rado: far_call lo mette in pagina 2 per il tempo di una chiamata (tools/place.py
; sceglie che cosa c'è). Gli altri banchi sono i dati.
;
; L'extern "C" di Rust è lo __sdcccall(1) di SDCC: il primo argomento a 8 bit in A, il secondo in L, un
; risultato a 8 bit in A; i primi due a 16 bit in HL e DE; IX si conserva.

	.module start
	.globl	_main
	.globl	l__INITIALIZER
	.globl	s__INITIALIZER
	.globl	s__INITIALIZED
	.globl	l__BSS
	.globl	s__BSS

RSLREG	= 0x0138		; legge il registro degli slot primari
ENASLT	= 0x0024		; mette uno slot su una pagina
CHGMOD	= 0x005F		; cambia modo dello schermo
CHPUT	= 0x00A2		; scrive un carattere
RAM_BANK = 2			; il terzo banco della ROM
FAR_BANK = 3
EXPTBL	= 0xFCC1		; per ogni slot primario: il bit 7 se è espanso
SLTTBL	= 0xFCC5		; per ogni slot primario: il registro dei secondari

	.area	_HEADER (ABS)
	.org	0x4000
	.db	0x41, 0x42		; "AB": una cartuccia
	.dw	init			; INIT
	.dw	0, 0, 0			; STATEMENT, DEVICE, TEXT
	.dw	0, 0, 0			; riservati
	.ascii	"DINOSHRK"

	.area	_HOME
	.area	_CODE
init:
	di
	ld	sp, #0xF380		; sotto le variabili del BIOS
	; Lo slot della pagina 1: bit 7 espanso, bit 3-2 secondario, bit 1-0 primario.
	call	RSLREG
	rrca
	rrca
	and	#0x03
	ld	c, a
	ld	b, #0
	ld	hl, #EXPTBL
	add	hl, bc
	ld	a, (hl)
	and	#0x80
	or	c
	ld	c, a
	jp	p, 1$			; non espanso: basta il primario
	inc	hl
	inc	hl
	inc	hl
	inc	hl			; SLTTBL + slot primario
	ld	a, (hl)
	and	#0x0C			; lo slot secondario della pagina 1
	or	c
	ld	c, a
1$:	ld	a, c
	ld	h, #0x80
	call	ENASLT			; la pagina 2 sul nostro slot
	ld	bc, #s__BSS - 0xC000	; il codice in RAM, fino alle variabili
	ld	a, b
	or	c
	jr	z, 2$
	ld	a, #RAM_BANK
	ld	(0x7000), a		; ASCII16: il suo banco in pagina 2
	ld	hl, #0x8000
	ld	de, #0xC000
	ldir
2$:	ld	a, #1
	ld	(0x7000), a		; ASCII16: il banco 1 in pagina 2
	call	gsinit
	ld	a, #1
	ld	(code_bank), a
	jp	_main

; void far_call(void (*routine)(void *), void *argument): una routine del banco lontano. Si chiama dal
; codice delle pagine 1 e 2 e della RAM, mai da quello lontano.
_far_call::
	ld	a, #FAR_BANK
	call	2$
	ex	de, hl			; l'argomento in HL
	call	1$
	ld	a, #1
	jr	2$
1$:	push	de
	ret
2$:	ld	(code_bank), a
	ld	(0x7000), a
	ret

; void mark(uint8_t what): non fa nulla, gli script di openMSX si fermano qui a leggere l'ora.
_mark::
	ret

; void port_out(uint8_t port, uint8_t value)
_port_out::
	ld	c, a
	out	(c), l
	ret

; uint8_t port_in(uint8_t port)
_port_in::
	ld	c, a
	in	a, (c)
	ret

; void irq_off(void), void irq_on(void)
_irq_off::
	di
	ret
_irq_on::
	ei
	ret

; void text_screen(void): SCREEN 0. Il BIOS può riaccendere le interruzioni.
_text_screen::
	push	ix
	xor	a
	call	CHGMOD
	di
	pop	ix
	ret

; void text_put(uint8_t character)
_text_put::
	push	ix
	call	CHPUT
	di
	pop	ix
	ret

	.area	_INITIALIZER
	.area	_GSINIT
gsinit:
	; Le variabili senza valore partono da zero: nella RAM può esserci di tutto.
	ld	bc, #l__BSS		; le static a zero di Rust (elf2rel mette .bss in _BSS)
	ld	a, b
	or	c
	jr	z, 3$
	ld	hl, #s__BSS
	ld	(hl), #0
	dec	bc
	ld	a, b
	or	c
	jr	z, 3$
	ld	de, #s__BSS + 1
	ldir
3$:	ld	bc, #l__INITIALIZER
	ld	a, b
	or	c
	jr	z, 2$
	ld	de, #s__INITIALIZED
	ld	hl, #s__INITIALIZER
	ldir
2$:
	.area	_GSFINAL
	ret

	.area	_DATA
	.area	_INITIALIZED
	.area	_BSEG
	.area	_BSS
code_bank::			; il banco del codice in pagina 2
	.ds	1
	.area	_HEAP

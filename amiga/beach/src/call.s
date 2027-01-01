| La chiamata a una funzione di una libreria di AmigaOS (ADR 0028). Rust non sa mettere la base
| della libreria in a6 e gli argomenti nei registri: lo fa questa funzione, chiamata come in C.
|
|   u32 dinoshark_call(u32 base, i32 offset, u32 d0, u32 d1, u32 a0, u32 a1)
|
| `offset` è quello della funzione nella tabella della libreria, negativo. Il risultato è d0, copiato
| anche in a0. Le funzioni di sistema sporcano d0, d1, a0 e a1, come le funzioni C su m68k; d2, a2 e
| a6, che C vuole intatti, si salvano qui.

	.text
	.globl	dinoshark_call
	.type	dinoshark_call, @function
dinoshark_call:
	movem.l	%d2/%a2/%a6, -(%sp)
	| Dopo i tre registri salvati e l'indirizzo di ritorno, gli argomenti partono da 16(%sp).
	move.l	16(%sp), %a6
	move.l	20(%sp), %d2
	lea	(%a6, %d2.l), %a2
	move.l	24(%sp), %d0
	move.l	28(%sp), %d1
	move.l	32(%sp), %a0
	move.l	36(%sp), %a1
	jsr	(%a2)
	movem.l	(%sp)+, %d2/%a2/%a6
	move.l	%d0, %a0
	rts
	.size	dinoshark_call, . - dinoshark_call

| La chiamata a una funzione di dos.library, che prende gli argomenti in d1, d2 e d3 (ADR 0057).
|
|   u32 dinoshark_dos(u32 base, i32 offset, u32 d1, u32 d2, u32 d3)

	.globl	dinoshark_dos
	.type	dinoshark_dos, @function
dinoshark_dos:
	movem.l	%d2/%d3/%a2/%a6, -(%sp)
	| Dopo i quattro registri salvati e l'indirizzo di ritorno, gli argomenti partono da 20(%sp).
	move.l	20(%sp), %a6
	move.l	24(%sp), %d0
	lea	(%a6, %d0.l), %a2
	move.l	28(%sp), %d1
	move.l	32(%sp), %d2
	move.l	36(%sp), %d3
	jsr	(%a2)
	movem.l	(%sp)+, %d2/%d3/%a2/%a6
	move.l	%d0, %a0
	rts
	.size	dinoshark_dos, . - dinoshark_dos

| Esegue `function` su un altro stack e poi rimette quello di prima, con StackSwap di exec.library
| (ADR 0073). In C non si può: tra i due scambi non si deve toccare lo stack.
|
|   i32 dinoshark_on_stack(u32 exec, StackSwapStruct *stack, i32 (*function)(void))

	.globl	dinoshark_on_stack
	.type	dinoshark_on_stack, @function
dinoshark_on_stack:
	movem.l	%d2/%a2/%a3/%a6, -(%sp)
	| Dopo i quattro registri salvati e l'indirizzo di ritorno, gli argomenti partono da 20(%sp).
	move.l	20(%sp), %a6
	move.l	24(%sp), %a2
	move.l	28(%sp), %a3
	move.l	%a2, %a0
	jsr	-732(%a6)
	jsr	(%a3)
	move.l	%d0, %d2
	move.l	%a2, %a0
	jsr	-732(%a6)
	move.l	%d2, %d0
	movem.l	(%sp)+, %d2/%a2/%a3/%a6
	rts
	.size	dinoshark_on_stack, . - dinoshark_on_stack

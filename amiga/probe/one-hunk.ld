/* La sonda in un solo hunk di codice. Il backend m68k di LLVM raggiunge le costanti con indirizzi
   relativi al PC a 16 bit, che nel formato Hunk non passano da un hunk all'altro: codice e costanti
   stanno insieme. AmigaDOS parte dal primo byte del primo hunk, quindi _start va per primo. */
SECTIONS {
  .text : { *(.text._start) *(.text .text.*) *(.rodata .rodata.*) }
  .data : { *(.data .data.*) }
  .bss  : { *(.bss .bss.*) *(COMMON) }
  /DISCARD/ : { *(.comment) *(.note*) *(.llvmbc) *(.llvmcmd) }
}

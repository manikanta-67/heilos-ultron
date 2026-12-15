; ULTRON's optional x86-64 XOR-fold checksum. Not cryptographic.
; SysV ABI: RDI=pointer, RSI=length. Win64 ABI: RCX=pointer, RDX=length.
bits 64
default rel
section .text

%ifidn __OUTPUT_FORMAT__, macho64
  global _ultron_xor_checksum
  _ultron_xor_checksum:
%else
  global ultron_xor_checksum
  ultron_xor_checksum:
%endif
%ifidn __OUTPUT_FORMAT__, win64
    mov r8, rcx
    mov r9, rdx
%else
    mov r8, rdi
    mov r9, rsi
%endif
    xor r11d, r11d
    mov r10, r9
    shr r10, 3
.loop_qword:
    test r10, r10
    jz .tail
    xor r11, qword [r8]
    add r8, 8
    dec r10
    jmp .loop_qword
.tail:
    and r9, 7
    test r9, r9
    jz .fold
.loop_byte:
    movzx edx, byte [r8]
    xor r11, rdx
    inc r8
    dec r9
    jnz .loop_byte
.fold:
    mov rax, r11
    mov rdx, rax
    shr rdx, 32
    xor eax, edx
    mov edx, eax
    shr edx, 16
    xor eax, edx
    mov edx, eax
    shr edx, 8
    xor eax, edx
    and eax, 0xff
    ret

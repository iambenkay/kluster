// Fatal boot vectors only. No return to interrupted code or shared stack.
.text
.balign 2048
.global boot_vectors
boot_vectors:
    .set slot, 0
    .rept 16
        mov x0, #slot
        b .Lboot_fault
        .balign 128
        .set slot, slot + 1
    .endr

.Lboot_fault:
    msr daifset, #0xf
    adrp x1, FAULT_STACK
    add x1, x1, :lo12:FAULT_STACK
    add sp, x1, #5, lsl #12
    b report_boot_fault

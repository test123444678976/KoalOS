.section ".text._start"
.global _start

_start:
    mrs     x0, mpidr_el1
    and     x0, x0, #0xFF
    cbz     x0, master_core

hang:
    wfe
    b       hang

master_core:
    mov     x0, #(3 << 20)
    msr     cpacr_el1, x0
    isb

    ldr     x0, =_start
    mov     sp, x0

    ldr     x0, =__bss_start
    ldr     x1, =__bss_end
    sub     x1, x1, x0
    cbz     x1, run_rust

bss_loop:
    str     xzr, [x0], #8
    sub     x1, x1, #8
    cbnz    x1, bss_loop

run_rust:
    bl      kmain
    b       hang

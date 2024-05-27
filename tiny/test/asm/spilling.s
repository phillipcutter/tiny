.global bb1
.align 4

bb1:
    SUB sp, sp, #64 // reserve space
    BL InputNum
    MOV X0, X17
    STR X0, [sp, #0] // store 2 on stack
    BL InputNum
    MOV X0, X17
    STR X0, [sp, #8] // store 3 on stack
    BL InputNum
    MOV X1, X17
    STR X1, [sp, #16] // store 4 on stack
    LDR X0, [sp, #8] // load 3 from stack
    ADD X2, X0, X0
    STR X2, [sp, #24] // store 5 on stack
    LDR X0, [sp, #0] // load 2 from stack
    LDR X1, [sp, #8] // load 3 from stack
    ADD X1, X0, X1
    STR X1, [sp, #32] // store 6 on stack
    LDR X0, [sp, #0] // load 2 from stack
    LDR X2, [sp, #16] // load 4 from stack
    ADD X1, X0, X2
    STR X1, [sp, #40] // store 7 on stack
    LDR X0, [sp, #0] // load 2 from stack
    LDR X2, [sp, #24] // load 5 from stack
    ADD X1, X0, X2
    STR X1, [sp, #48] // store 8 on stack
    LDR X0, [sp, #0] // load 2 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #8] // load 3 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #16] // load 4 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #24] // load 5 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #32] // load 6 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #40] // load 7 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #48] // load 8 from stack
    MOV X17, X0
    BL OutputNum
    ADD sp, sp, #64 // restore stack
    BL exit


exit:
    BL _exit // Call C library function exit to cleanup
// Setup the parameters to exit the program
// and then call the kernel to do it.
	mov     X0, #0		// Use 0 return code
	mov     X16, #1		// System call number 1 terminates this program
	svc     #0x80		// Call kernel to terminate the program

InputNum:
    // Save frame pointer, link register, and X0-X16
    STP X29, X30, [SP, #-16]!
    STP X0, X1, [SP, #-16]!
    STP X2, X3, [SP, #-16]!
    STP X4, X5, [SP, #-16]!
    STP X6, X7, [SP, #-16]!
    STP X8, X9, [SP, #-16]!
    STP X10, X11, [SP, #-16]!
    STP X12, X13, [SP, #-16]!
    STP X14, X15, [SP, #-16]!
    STR X16, [SP, #-16]!

    ADRP    X0, input_format@PAGE
    ADD X0, X0, input_format@PAGEOFF
    ADRP    X11, num@PAGE
    ADD X11, X11, num@PAGEOFF
    STR X11, [SP, #-16]!
    BL _scanf
    ADD SP, SP, #16

    // READ NUMBER FROM DATA AND MOVE TO STACK FOR PRINTING
    ADRP    X10, num@PAGE
    ADD X10, X10, num@PAGEOFF
    LDR X17, [X10]
    AND X17, X17, #0xFFFFFFFF   // Clear the upper 32 bits of X17
    SXTW X17, W17              // Sign extend the lower 32 bits to 64 bits

    // Restore X0-X16, link register, and frame pointer
    LDR X16, [SP], #16
    LDP X14, X15, [SP], #16
    LDP X12, X13, [SP], #16
    LDP X10, X11, [SP], #16
    LDP X8, X9, [SP], #16
    LDP X6, X7, [SP], #16
    LDP X4, X5, [SP], #16
    LDP X2, X3, [SP], #16
    LDP X0, X1, [SP], #16
    LDP X29, X30, [SP], #16
    ret

OutputNum:
    // Save frame pointer, link register, and X0-X16
    STP X29, X30, [SP, #-16]!
    STP X0, X1, [SP, #-16]!
    STP X2, X3, [SP, #-16]!
    STP X4, X5, [SP, #-16]!
    STP X6, X7, [SP, #-16]!
    STP X8, X9, [SP, #-16]!
    STP X10, X11, [SP, #-16]!
    STP X12, X13, [SP, #-16]!
    STP X14, X15, [SP, #-16]!
    STR X16, [SP, #-16]!

    // LOAD THE PRINTF FORMATTED MESSAGE
    STR X17, [SP, #-16]!
    ADRP    X0, output_format@PAGE
    ADD X0, X0, output_format@PAGEOFF
    BL  _printf

    // Decrement SP to remove the number from the stack
    ADD SP, SP, #16

    // Restore X0-X16, link register, and frame pointer
    LDR X16, [SP], #16
    LDP X14, X15, [SP], #16
    LDP X12, X13, [SP], #16
    LDP X10, X11, [SP], #16
    LDP X8, X9, [SP], #16
    LDP X6, X7, [SP], #16
    LDP X4, X5, [SP], #16
    LDP X2, X3, [SP], #16
    LDP X0, X1, [SP], #16
    LDP X29, X30, [SP], #16
    ret

.data
.balign 4
num:    .word 32
.balign 4
input_format:   .asciz "%u"
.balign 4
output_format:  .asciz "%d\n"

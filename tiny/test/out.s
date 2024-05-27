.global bb1
.align 4

bb1:
    SUB sp, sp, #96 // reserve space
    BL InputNum
    MOV X6, X17
    STR X6, [sp, #0] // store 2 on stack
    LDR X6, [sp, #0]
    STR X6, [sp, #8] // store 3 on stack
    STR X6, [sp, #16] // store 4 on stack
    LDR X6, [sp, #0]
    STR X0, [sp, #24] // store 6 on stack
bb2:
    LDR X6, [sp, #16]
    CMP X6, #10
    BGE bb13
bb3:
    LDR X0, [sp, #16]
    ADD X0, X0, #1
    STR X0, [sp, #32] // store 11 on stack
    LDR X0, [sp, #24]
    ADD X0, X0, #1
    MOV X1, X0 // Move val from 12 to 13
    LDR X2, [sp, #24]
bb4:
    CMP X2, #11
    BGE bb12
bb5:
    LDR X6, [sp, #32]
    CMP X6, #5
    BGE bb10
bb6:
    LDR X3, [sp, #8]
    ADD X3, X3, #1
    ADD X4, X2, #1
    MOV X17, X4
    BL OutputNum
    LDR X6, [sp, #32]
    MOV X17, X6
    BL OutputNum
    CMP X3, #5
    BNE bb8
bb7:
    MOV X17, X4
    BL OutputNum
    B bb9
bb8:
    MOV X17, X4
    BL OutputNum
    LDR X6, [sp, #32]
    MOV X17, X6
    BL OutputNum
bb9:
    MOV X6, X3 // Move val from 21 to 33
    MOV X7, X4 // Move val from 22 to 34
    B bb11
bb10:
    ADD X5, X2, #1
    MOV X6, X1 // Move val from 13 to 33
    MOV X7, X5 // Move val from 32 to 34
bb11:
    MOV X1, X6 // Move val from 33 to 13
    MOV X2, X7 // Move val from 34 to 14
    B bb4
bb12:
    LDR X6, [sp, #8]
    ADD X6, X6, #1
    STR X6, [sp, #8] // store 3 on stack
    LDR X6, [sp, #32]
    STR X6, [sp, #16] // store 4 on stack
    STR X0, [sp, #24] // store 6 on stack
    B bb2
bb13:
    LDR X0, [sp, #16]
    MOV X17, X0
    BL OutputNum
    ADD sp, sp, #96 // restore stack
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

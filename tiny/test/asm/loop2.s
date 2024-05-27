.global bb1
.align 4

bb1:
    SUB sp, sp, #48 // reserve space
    BL InputNum
    MOV X0, X17
    BL InputNum
    MOV X1, X17
    STR X0, [sp, #0] // load into 5
    STR X1, [sp, #8] // load into 6
    MOV X2, #0 // Move val from 1 to 7
    MOV X3, #1 // Move val from 4 to 8
bb2:
    LDR X0, [sp, #0] // load 5 from stack
    CMP X3, X0
    BGT bb16
bb3:
    MOV X4, X2 // Move val from 7 to 11
    MOV X0, #1 // Move val from 4 to 12
bb4:
    LDR X1, [sp, #8] // load 6 from stack
    CMP X0, X1
    BGT bb15
bb5:
    MUL X1, X3, X0
    CMP X1, #3
    BNE bb7
bb6:
    ADD X2, X4, X1
    B bb8
bb7:
    MOV X2, X4 // Move val from 11 to 20
bb8:
    CMP X1, #6
    BNE bb10
bb9:
    ADD X2, X2, X1
    B bb11
bb10:
bb11:
    CMP X1, #9
    BNE bb13
bb12:
    ADD X1, X2, X1
    B bb14
bb13:
    MOV X1, X2 // Move val from 27 to 34
bb14:
    ADD X0, X0, #1
    MOV X4, X1 // Move val from 34 to 11
    B bb4
bb15:
    ADD X3, X3, #1
    LDR X0, [sp, #0] // load 5 from stack
    STR X0, [sp, #0] // load into 5
    LDR X1, [sp, #8] // load 6 from stack
    STR X1, [sp, #8] // load into 6
    MOV X2, X4 // Move val from 11 to 7
    B bb2
bb16:
    MOV X17, X2
    BL OutputNum
    ADD sp, sp, #48 // restore stack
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

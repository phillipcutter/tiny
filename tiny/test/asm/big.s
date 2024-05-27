.global bb1
.align 4

bb1:
    SUB sp, sp, #16 // reserve space
    BL InputNum
    MOV X0, X17
    BL InputNum
    MOV X1, X17
    ADD X2, X0, X1
    SUB X3, X0, X1
    MUL X4, X0, X1
    CMP X1, #0
    BEQ bb3
bb2:
    SDIV X0, X0, X1
    B bb4
bb3:
bb4:
    MOV X0, #0 // Move val from 1 to 13
    MOV X1, #0 // Move val from 1 to 14
bb5:
    CMP X0, #5
    BGE bb10
bb6:
    ADD X5, X0, #1
    CMP X5, #3
    BGE bb8
bb7:
    ADD X0, X1, X5
    B bb9
bb8:
    SUB X0, X1, X5
bb9:
    MOV X0, X5 // Move val from 19 to 13
    MOV X1, X0 // Move val from 25 to 14
    B bb5
bb10:
    MOV X5, X2 // Move val from 4 to 29
    MOV X6, X3 // Move val from 5 to 30
    MOV X1, X0 // Move val from 13 to 31
    MOV X0, X1 // Move val from 14 to 32
bb11:
    CMP X5, #10
    BGE bb22
bb12:
    ADD X7, X5, #1
    CMP X6, #5
    BLE bb17
bb13:
    MOV X2, X0 // Move val from 32 to 39
bb14:
    CMP X2, #15
    BGE bb16
bb15:
    ADD X0, X2, #1
    MOV X2, X0 // Move val from 43 to 39
    B bb14
bb16:
    MOV X8, #0 // Move val from 1 to 55
    MOV X9, X1 // Move val from 31 to 56
    MOV X10, X2 // Move val from 39 to 57
    B bb21
bb17:
    ADD X5, X6, #1
    MOV X6, X1 // Move val from 31 to 47
bb18:
    CMP X6, #20
    BGE bb20
bb19:
    ADD X1, X6, #2
    MOV X6, X1 // Move val from 52 to 47
    B bb18
bb20:
    MOV X8, X5 // Move val from 46 to 55
    MOV X9, X6 // Move val from 47 to 56
    MOV X10, X0 // Move val from 32 to 57
bb21:
    MOV X5, X7 // Move val from 36 to 29
    MOV X6, X8 // Move val from 55 to 30
    MOV X1, X9 // Move val from 56 to 31
    MOV X0, X10 // Move val from 57 to 32
    B bb11
bb22:
    MOV X17, X5
    BL OutputNum
    MOV X17, X6
    BL OutputNum
    MOV X17, X4
    BL OutputNum
    MOV X17, X3
    BL OutputNum
    MOV X17, X4
    BL OutputNum
    ADD sp, sp, #16 // restore stack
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

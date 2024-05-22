.global bb1
.align 4

bb1:
    BL InputNum
    MOV X0, X17
    BL InputNum
    MOV X1, X17
bb2:
    CMP X0, #10
    BGE bb13
bb3:
    ADD X2, X0, #1
    CMP X1, #5
    BLE bb8
bb4:
    MOV X3, #0 // Move val from 1 to 14
bb5:
    CMP X3, #15
    BGE bb7
bb6:
    ADD X4, X3, #1
    MOV X3, X4 // Move val from 18 to 14
    B bb5
bb7:
    MOV X0, #0 // Move val from 1 to 32
    MOV X5, #0 // Move val from 1 to 30
    MOV X0, X3 // Move val from 14 to 31
    B bb12
bb8:
    ADD X5, X1, #1
    MOV X6, #0 // Move val from 1 to 22
bb9:
    CMP X6, #20
    BGE bb11
bb10:
    MOV X19, #2
    MUL X7, X6, X19
    MOV X6, X7 // Move val from 27 to 22
    B bb9
bb11:
    MOV X0, #0 // Move val from 1 to 31
    MOV X0, X6 // Move val from 22 to 32
bb12:
    MOV X0, X2 // Move val from 10 to 4
    MOV X1, X5 // Move val from 30 to 5
    B bb2
bb13:
    MOV X17, X0
    BL OutputNum
    MOV X17, X1
    BL OutputNum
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

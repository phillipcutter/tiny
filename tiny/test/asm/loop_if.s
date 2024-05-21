.global bb1
.align 4

_start:
    // BL InputNum // Returns the number in X17, MOV to wherever we want to store it
    // MOV X1, X17

    // MOV X17, X1
    // BL OutputNum // Input must be in X17

    // Start of program (the following comment is replaced with instructions)
    //INSTRUCTIONS

    BL exit

bb1:
    BL InputNum
    MOV X8, X17
    MOV X2, X8
    MOV X1, #0
    MOV X1, #0
bb2:
    CMP X1, #10
    BGE bb13
bb3:
    ADD X12, X8, #1
    ADD X1, X2, #1
    MOV X1, X12
bb4:
    CMP X2, #11
    BGE bb12
bb5:
    CMP X1, #5
    BGE bb10
bb6:
    ADD X10, X2, #1
    MOV X17, X10
    BL OutputNum
    MOV X17, X10
    BL OutputNum
    CMP X12, #5
    BEQ bb8
bb7:
    MOV X10, #0
    B bb9
bb8:
    MOV X17, X10
    BL OutputNum
    MOV X17, X10
    BL OutputNum
bb9:
    MOV X2, X10
    MOV X1, X12
    MOV X1, X10
    B bb11
bb10:
bb11:
    B bb4
bb12:
    MOV X8, X12
    B bb2
bb13:
    MOV X17, X1
    BL OutputNum
    BL exit


exit:
// Setup the parameters to exit the program
// and then call the kernel to do it.
	mov     X0, #1		// Use 0 return code
	mov     X16, #0		// System call number 1 terminates this program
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

.global bb1
.align 4

bb1:
    SUB sp, sp, #160 // reserve space
    BL InputNum
    MOV X0, X17
    STR X0, [sp, #0] // store 2 on stack
    BL InputNum
    MOV X0, X17
    STR X0, [sp, #8] // store 3 on stack
    LDR X2, [sp, #0] // load 2 from stack
    LDR X1, [sp, #8] // load 3 from stack
    ADD X0, X2, X1
    STR X0, [sp, #16] // store 4 on stack
    LDR X2, [sp, #0] // load 2 from stack
    LDR X1, [sp, #8] // load 3 from stack
    SUB X0, X2, X1
    STR X0, [sp, #24] // store 5 on stack
    LDR X2, [sp, #0] // load 2 from stack
    LDR X1, [sp, #8] // load 3 from stack
    MUL X0, X2, X1
    STR X0, [sp, #32] // store 6 on stack
    LDR X1, [sp, #8] // load 3 from stack
    CMP X1, #0
    BEQ bb3
bb2:
    LDR X1, [sp, #0] // load 2 from stack
    LDR X0, [sp, #8] // load 3 from stack
    SDIV X0, X1, X0
    MOV X1, X0 // Move val from 9 to 10
    B bb4
bb3:
    MOV X1, #0 // Move val from 1 to 10
bb4:
    MOV X0, #0
    STR X0, [sp, #40] // load into 13
    MOV X0, #0
    STR X0, [sp, #48] // load into 14
bb5:
    LDR X0, [sp, #40] // load 13 from stack
    CMP X0, #5
    BGE bb10
bb6:
    LDR X0, [sp, #40] // load 13 from stack
    ADD X0, X0, #1
    STR X0, [sp, #56] // store 19 on stack
    LDR X0, [sp, #56] // load 19 from stack
    CMP X0, #3
    BGE bb8
bb7:
    LDR X0, [sp, #48] // load 14 from stack
    LDR X1, [sp, #56] // load 19 from stack
    ADD X0, X0, X1
    STR X0, [sp, #64] // load into 25
    B bb9
bb8:
    LDR X0, [sp, #48] // load 14 from stack
    LDR X1, [sp, #56] // load 19 from stack
    SUB X1, X0, X1
    STR X1, [sp, #64] // load into 25
bb9:
    LDR X0, [sp, #56] // load 19 from stack
    STR X0, [sp, #40] // load into 13
    LDR X1, [sp, #64] // load 25 from stack
    STR X1, [sp, #48] // load into 14
    B bb5
bb10:
    LDR X0, [sp, #16] // load 4 from stack
    STR X0, [sp, #72] // load into 29
    LDR X0, [sp, #24] // load 5 from stack
    STR X0, [sp, #80] // load into 30
    LDR X1, [sp, #40] // load 13 from stack
    STR X1, [sp, #88] // load into 31
    LDR X2, [sp, #48] // load 14 from stack
    STR X2, [sp, #96] // load into 32
bb11:
    LDR X0, [sp, #72] // load 29 from stack
    CMP X0, #10
    BGE bb22
bb12:
    LDR X0, [sp, #72] // load 29 from stack
    ADD X0, X0, #1
    STR X0, [sp, #104] // store 36 on stack
    LDR X1, [sp, #80] // load 30 from stack
    CMP X1, #5
    BLE bb17
bb13:
    LDR X1, [sp, #96] // load 32 from stack
    STR X1, [sp, #112] // load into 39
bb14:
    LDR X0, [sp, #112] // load 39 from stack
    CMP X0, #15
    BGE bb16
bb15:
    LDR X0, [sp, #112] // load 39 from stack
    ADD X0, X0, #1
    STR X0, [sp, #112] // load into 39
    B bb14
bb16:
    MOV X0, #0
    STR X0, [sp, #136] // load into 55
    LDR X1, [sp, #88] // load 31 from stack
    STR X1, [sp, #144] // load into 56
    LDR X2, [sp, #112] // load 39 from stack
    STR X2, [sp, #152] // load into 57
    B bb21
bb17:
    LDR X0, [sp, #80] // load 30 from stack
    ADD X2, X0, #1
    STR X2, [sp, #120] // store 46 on stack
    LDR X1, [sp, #88] // load 31 from stack
    STR X1, [sp, #128] // load into 47
bb18:
    LDR X0, [sp, #128] // load 47 from stack
    CMP X0, #20
    BGE bb20
bb19:
    LDR X0, [sp, #128] // load 47 from stack
    ADD X0, X0, #2
    STR X0, [sp, #128] // load into 47
    B bb18
bb20:
    LDR X0, [sp, #120] // load 46 from stack
    STR X0, [sp, #136] // load into 55
    LDR X2, [sp, #128] // load 47 from stack
    STR X2, [sp, #144] // load into 56
    LDR X1, [sp, #96] // load 32 from stack
    STR X1, [sp, #152] // load into 57
bb21:
    LDR X1, [sp, #104] // load 36 from stack
    STR X1, [sp, #72] // load into 29
    LDR X1, [sp, #136] // load 55 from stack
    STR X1, [sp, #80] // load into 30
    LDR X0, [sp, #144] // load 56 from stack
    STR X0, [sp, #88] // load into 31
    LDR X0, [sp, #152] // load 57 from stack
    STR X0, [sp, #96] // load into 32
    B bb11
bb22:
    LDR X0, [sp, #72] // load 29 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #80] // load 30 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #32] // load 6 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #24] // load 5 from stack
    MOV X17, X0
    BL OutputNum
    LDR X0, [sp, #32] // load 6 from stack
    MOV X17, X0
    BL OutputNum
    ADD sp, sp, #160 // restore stack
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

.global bb1
.align 4

func6_bb1:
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
    
    SUB sp, sp, #128
    LDR X0, [SP, #304] // 160 + (1 - 0) * 16 + 128
    STR X0, [sp, #0] // store 2 on stack
    LDR X0, [SP, #288] // 160 + (1 - 1) * 16 + 128
    STR X0, [sp, #8] // store 3 on stack
    LDR X1, [sp, #0] // load 2 from stack
    STR X1, [sp, #16] // load into 5
    LDR X0, [sp, #8] // load 3 from stack
    STR X0, [sp, #24] // load into 6
    MOV X0, #0
    STR X0, [sp, #32] // load into 7
    MOV X0, #1
    STR X0, [sp, #40] // load into 8
func6_bb2:
    LDR X1, [sp, #40] // load 8 from stack
    CMP X1, #0
    BEQ func6_bb13
func6_bb3:
    LDR X0, [sp, #16] // load 5 from stack
    MUL X1, X0, X0
    STR X1, [sp, #48] // store 11 on stack
    LDR X0, [sp, #24] // load 6 from stack
    MUL X1, X0, X0
    STR X1, [sp, #56] // store 12 on stack
    LDR X0, [sp, #48] // load 11 from stack
    LDR X2, [sp, #56] // load 12 from stack
    ADD X0, X0, X2
    MOV X17, #10000
    MUL X1, X17, X17
    MOV X17, #4
    MUL X1, X17, X1
    CMP X0, X1
    BLE func6_bb5
func6_bb4:
    MOV X0, #0 // Move val from 1 to 20
    B func6_bb6
func6_bb5:
    LDR X1, [sp, #40] // load 8 from stack
    MOV X0, X1 // Move val from 8 to 20
func6_bb6:
    LDR X1, [sp, #32] // load 7 from stack
    CMP X1, #100
    BLT func6_bb8
func6_bb7:
    MOV X0, #0
    STR X0, [sp, #64] // load into 26
    B func6_bb9
func6_bb8:
    STR X0, [sp, #64] // load into 26
func6_bb9:
    LDR X0, [sp, #64] // load 26 from stack
    CMP X0, #0
    BEQ func6_bb11
func6_bb10:
    LDR X0, [sp, #48] // load 11 from stack
    LDR X1, [sp, #56] // load 12 from stack
    SUB X0, X0, X1
    MOV X19, #10000
    SDIV X0, X0, X19
    LDR X1, [sp, #0] // load 2 from stack
    ADD X2, X0, X1
    STR X2, [sp, #72] // store 33 on stack
    LDR X0, [sp, #16] // load 5 from stack
    LDR X1, [sp, #24] // load 6 from stack
    MUL X0, X0, X1
    MOV X17, #2
    MUL X0, X17, X0
    MOV X19, #10000
    SDIV X0, X0, X19
    LDR X1, [sp, #8] // load 3 from stack
    ADD X1, X0, X1
    STR X1, [sp, #80] // store 38 on stack
    LDR X0, [sp, #32] // load 7 from stack
    ADD X2, X0, #1
    STR X2, [sp, #88] // store 39 on stack
    LDR X1, [sp, #72] // load 33 from stack
    STR X1, [sp, #96] // load into 40
    LDR X2, [sp, #80] // load 38 from stack
    STR X2, [sp, #104] // load into 41
    LDR X2, [sp, #88] // load 39 from stack
    STR X2, [sp, #112] // load into 42
    LDR X2, [sp, #72] // load 33 from stack
    MOV X0, X2 // Move val from 33 to 43
    B func6_bb12
func6_bb11:
    LDR X0, [sp, #16] // load 5 from stack
    STR X0, [sp, #96] // load into 40
    LDR X0, [sp, #24] // load 6 from stack
    STR X0, [sp, #104] // load into 41
    LDR X0, [sp, #32] // load 7 from stack
    STR X0, [sp, #112] // load into 42
    MOV X0, #0 // Move val from 1 to 43
func6_bb12:
    LDR X2, [sp, #96] // load 40 from stack
    STR X2, [sp, #16] // load into 5
    LDR X2, [sp, #104] // load 41 from stack
    STR X2, [sp, #24] // load into 6
    LDR X1, [sp, #112] // load 42 from stack
    STR X1, [sp, #32] // load into 7
    LDR X1, [sp, #64] // load 26 from stack
    STR X1, [sp, #40] // load into 8
    B func6_bb2
func6_bb13:
    LDR X0, [sp, #32] // load 7 from stack
    ADD sp, sp, #128
    MOV X17, X0
    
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
    
    ADD SP, SP, #32 // Restore stack after loading params
    RET
bb1:
    SUB sp, sp, #32 // reserve space
    MOV X0, #0 // Move val from 1 to 2
    MOV X0, #0
    STR X0, [sp, #0] // load into 3
bb2:
    LDR X1, [sp, #0] // load 3 from stack
    CMP X1, #200
    BGE bb10
bb3:
    MOV X0, #0
    STR X0, [sp, #8] // load into 7
bb4:
    LDR X1, [sp, #8] // load 7 from stack
    CMP X1, #200
    BGE bb9
bb5:
    LDR X0, [sp, #8] // load 7 from stack
    SUB X0, X0, #100
    MOV X17, #4
    MOV X19, #10000
    MUL X1, X17, X19
    MUL X0, X0, X1
    MOV X19, #200
    SDIV X1, X0, X19
    STR X1, [sp, #16] // store 16 on stack
    LDR X0, [sp, #0] // load 3 from stack
    SUB X0, X0, #100
    MOV X17, #4
    MOV X19, #10000
    MUL X1, X17, X19
    MUL X0, X0, X1
    MOV X19, #200
    SDIV X0, X0, X19
    LDR X1, [sp, #16] // load 16 from stack
    SUB SP, SP, #16
    STR X1, [SP]
    SUB SP, SP, #16
    STR X0, [SP]
    BL func6_bb1
    MOV X0, X17
    CMP X0, #100
    BNE bb7
bb6:
    MOV X17, #8
    BL OutputNum
    B bb8
bb7:
    MOV X17, #1
    BL OutputNum
bb8:
    LDR X0, [sp, #8] // load 7 from stack
    ADD X0, X0, #1
    STR X0, [sp, #8] // load into 7
    B bb4
bb9:
    LDR X0, [sp, #0] // load 3 from stack
    ADD X1, X0, #1
    BL OutputNewLine
    LDR X2, [sp, #8] // load 7 from stack
    MOV X0, X2 // Move val from 7 to 2
    STR X1, [sp, #0] // load into 3
    B bb2
bb10:
    ADD sp, sp, #32 // restore stack
    BL tiny_exit


tiny_exit:
    mov X0, #0		// Use 0 return code
    BL _exit // Call C library function exit to cleanup
// // Setup the parameters to exit the program
// // and then call the kernel to do it.
// 	mov     X16, #1		// System call number 1 terminates this program
// 	svc     #0x80		// Call kernel to terminate the program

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

    // Call scanf
    ADRP    X0, input_format@PAGE
    ADD X0, X0, input_format@PAGEOFF
    ADRP    X11, num@PAGE
    ADD X11, X11, num@PAGEOFF
    STR X11, [SP, #-16]!
    BL _scanf
    ADD SP, SP, #16

    // Load the number from the stack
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

    // Load number into stack and call printf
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

OutputNewLine:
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

    // Call printf
    ADRP    X0, output_newline@PAGE
    ADD X0, X0, output_newline@PAGEOFF
    BL  _printf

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
output_format:  .asciz "%d"
.balign 4
output_newline: .asciz "\n"

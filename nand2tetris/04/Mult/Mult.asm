// This file is part of www.nand2tetris.org
// and the book "The Elements of Computing Systems"
// by Nisan and Schocken, MIT Press.
// File name: projects/4/Mult.asm

// Multiplies R0 and R1 and stores the result in R2.
// (R0, R1, R2 refer to RAM[0], RAM[1], and RAM[2], respectively.)
// The algorithm is based on repetitive addition.

//// Replace this comment with your code.
@R0
D=M
@R2
M=-D
/*
    0일때도 계산하도록 했는데
    승수 (multiplier)가 커질수록 성능이 좋아짐
*/
(LOOP)
    @R0
    D=M
    @R2
    M=D+M
    @R1
    M=M-1
    D=M
    @LOOP
    D;JGE
(END)
    @END
    0;JMP

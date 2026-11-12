;[BUILTIN-BLOCK-START]
_multiply_equals__i24:
   ;-----------------------------------------------------;
   ; Returns the product of ZP1 * ZP2.                   ;
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = MULTIPLICAND (FIRST OPERAND).            ;
   ; ZP_PTR_2 = MULTIPLIER (SECOND OPERAND).             ;
   ;-----------------------------------------------------;
   ; ctr @ X: iteration counter                          ;
   ; top @ r2-r2+2: multiplicand (X in X/Y)              ;
   ; bot @ r4-r4+2: multiplier (Y in X/Y)                ;
   ; res @ r6-r6+2: product                              ;
   ; neg @ r8: if result is negative                     ;
   ;-----------------------------------------------------;

   ; setup iteration counter
   ldx #24 ; ctr

   ; zero out res and Y
   lda #0
   sta r6   ; res_L
   sta r6+1 ; res_M
   sta r6+2 ; res_H
   tay ; set Y to zero

   ; load multiplicand/multiplier values into r2/r4
   lda (ZP_PTR_1),y
   sta r2 ; top_L
   lda (ZP_PTR_2),y
   sta r4 ; bot_L
   ;
   iny
   lda (ZP_PTR_1),y
   sta r2+1 ; top_M
   lda (ZP_PTR_2),y
   sta r4+1 ; bot_M
   ;
   iny
   lda (ZP_PTR_1),y
   sta r2+2 ; top_H
   lda (ZP_PTR_2),y
   sta r4+2 ; bot_H

   ; determine if resulting value is negative
   lda r2+2 ; top_H
   and #$80
   sta r8 ; neg
   lda r4+2 ; bot_H
   and #$80
   eor r8 ; neg
   sta r8 ; neg; result is negative if non-zero

   ; check if `top` needs to be flipped
   lda r2+2 ; top_H
   bpl @check_bot ; positive; don't flip

   ; flip `top` value
   lda r2 ; top_L
   eor #$FF
   clc
   adc #1
   sta r2 ; top_L
   ; byte 2
   lda r2+1 ; top_M
   eor #$FF
   adc #0
   sta r2+1 ; top_M
   ; byte 3
   lda r2+2 ; top_H
   eor #$FF
   adc #0
   sta r2+2 ; top_H

@check_bot:
   ; check if `bot` needs to be flipped
   lda r4+2 ; bot_H
   bpl @it_loop ; positive; don't flip

   ; flip `bot` value
   lda r4 ; bot_L
   eor #$FF
   clc
   adc #1
   sta r4 ; bot_L
   ; byte 2
   lda r4+1 ; bot_M
   eor #$FF
   adc #0
   sta r4+1 ; bot_M
   ; byte 3
   lda r4+2 ; bot_H
   eor #$FF
   adc #0
   sta r4+2 ; bot_H

@it_loop:
   ; shift multiplier; low bit moves into carry
   lsr r4+2 ; bot_H
   ror r4+1 ; bot_M
   ror r4   ; bot_L

   bcc @shift_top ; multiplier bit is 0; nothing to add

   ; res += top
   clc
   lda r6   ; res_L
   adc r2   ; top_L
   sta r6   ; res_L
   ;
   lda r6+1 ; res_M
   adc r2+1 ; top_M
   sta r6+1 ; res_M
   ;
   lda r6+2 ; res_H
   adc r2+2 ; top_H
   sta r6+2 ; res_H

@shift_top:
   ; top <<= 1; next partial product
   asl r2   ; top_L
   rol r2+1 ; top_M
   rol r2+2 ; top_H

   dex ; ctr--
   bne @it_loop

   ; check if `res` needs to be flipped
   lda r8 ; neg
   cmp #0
   bne @neg_result ; result is negative
   ; else: result is positive
   bra @return

@neg_result:
   lda r6 ; res_L
   eor #$FF
   clc
   adc #1
   sta r6 ; res_L
   ; byte 2
   lda r6+1 ; res_M
   eor #$FF
   adc #0
   sta r6+1 ; res_M
   ; byte 3
   lda r6+2 ; res_H
   eor #$FF
   adc #0
   sta r6+2 ; res_H

@return:
   ; store result back into ZP_PTR_1
   ldy #0
   lda r6 ; res_L
   sta (ZP_PTR_1),y
   iny
   lda r6+1 ; res_M
   sta (ZP_PTR_1),y
   iny
   lda r6+2 ; res_H
   sta (ZP_PTR_1),y

   rts

;[BUILTIN-BLOCK-START]
_multiply_equals__u24:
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
   ;-----------------------------------------------------;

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

   ; setup iteration counter
   ldx #24 ; ctr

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

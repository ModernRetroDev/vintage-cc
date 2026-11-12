;[BUILTIN-BLOCK-START]
_multiply_equals__i8:
   ;-----------------------------------------------------;
   ; Returns the product of A * Y.                       ;
   ;-----------------------------------------------------;
   ; A = MULTIPLICAND (FIRST OPERAND).                   ;
   ; Y = MULTIPLIER (SECOND OPERAND).                    ;
   ;-----------------------------------------------------;
   ; ctr @ X: iteration counter                          ;
   ; top @ r0: multiplicand                              ;
   ; bot @ r1: multiplier                                ;
   ; neg @ r2: if result is negative                     ;
   ;-----------------------------------------------------;
   sta r0 ; top
   sty r1 ; bot

   ; setup iteration counter
   ldx #8 ; ctr

   ; determine if result is negative
   and #$80
   sta r2 ; neg
   tya
   and #$80
   eor r2 ; neg
   sta r2 ; neg; result is negative if non-zero

   ; check if `top` needs to be flipped
   lda r0 ; top
   bpl @check_bot ; positive; don't flip
   eor #$FF
   clc
   adc #1
   sta r0 ; top

@check_bot:
   ; check if `bot` needs to be flipped
   lda r1 ; bot
   bpl @pre_loop ; positive; don't flip
   eor #$FF
   clc
   adc #1
   sta r1 ; bot

@pre_loop:
   lda #0 ; zero out result
@it_loop:
   lsr r1 ; shift multiplier; low bit moves into carry
   bcc @it_check ; multiplier bit is 0; nothing to add
   clc
   adc r0 ; res + top

@it_check:
   asl r0 ; top <<= 1; next partial product

   dex ; ctr--
   bne @it_loop

   ; check if `res` needs to be flipped
   tax ; store res to X
   lda r2 ; neg
   cmp #0
   bne @neg_result ; result is negative
   ; else: result is positive
   txa
   ; A contains the product
   rts

@neg_result:
   txa
   eor #$FF
   clc
   adc #1
   ; A contains the product
   rts

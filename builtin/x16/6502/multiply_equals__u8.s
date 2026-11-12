;[BUILTIN-BLOCK-START]
_multiply_equals__u8:
   ;-----------------------------------------------------;
   ; Returns the product of A * Y.                       ;
   ;-----------------------------------------------------;
   ; A = MULTIPLICAND (FIRST OPERAND).                   ;
   ; Y = MULTIPLIER (SECOND OPERAND).                    ;
   ;-----------------------------------------------------;
   ; ctr @ X: iteration counter                          ;
   ; top @ r0: multiplicand                              ;
   ; bot @ r1: multiplier                                ;
   ;-----------------------------------------------------;
   sta r0 ; top
   sty r1 ; bot
   lda #0 ; res

   ; setup iteration counter
   ldx #8 ; ctr

@it_loop:
   lsr r1 ; shift multiplier; low bit moves into carry
   bcc @it_check ; multiplier bit is 0; nothing to add
   clc
   adc r0 ; res + top

@it_check:
   asl r0 ; top <<= 1; next partial product

   dex ; ctr--
   bne @it_loop

   ; A contains the product
   rts

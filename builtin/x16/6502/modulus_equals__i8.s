;[BUILTIN-BLOCK-START]
_modulus_equals__i8:
   ;-----------------------------------------------------;
   ; Returns the remainder of A / X .                    ;
   ;-----------------------------------------------------;
   ; A = DIVIDEND (VALUE BEING DIVIDED).                 ;
   ; Y = DIVISIOR (VALUE TO DIVIDE BY).                  ;
   ;-----------------------------------------------------;
   ; ctr @ X: iteration counter                          ;
   ; top @ r0: remainder                                 ;
   ; bot @ r1: divisor                                   ;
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
   asl r0 ; shift dividend; bit moves into carry
   rol ; shift dividend left;

   cmp r1
   bcc @it_check ; top < bot
   sec
   sbc r1 ; top - bot

@it_check:
   dex ; ctr--
   bne @it_loop

   ; check if `res` needs to be flipped
   tax ; store res to X
   lda r2 ; neg
   cmp #0
   bne @neg_result ; result is negative
   ; else: result is positive
   txa
   ; A contains the remainder
   rts

@neg_result:
   txa
   eor #$FF
   clc
   adc #1
   ; A contains the remainder
   rts

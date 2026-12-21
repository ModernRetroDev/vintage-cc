;[BUILTIN-BLOCK-START]
_modulus_equals__i24:
   ;-----------------------------------------------------;
   ; Returns the remainder of ZP1 / ZP2.                 ;
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = DIVIDEND (VALUE BEING DIVIDED).          ;
   ; ZP_PTR_2 = DIVISIOR (VALUE TO DIVIDE BY).           ;
   ;-----------------------------------------------------;
   ; ON RETURN: A = 0 ON SUCCESS, 1 IF DIVISIOR IS ZERO  ;
   ;            (ZP_PTR_1 IS LEFT UNCHANGED ON FAILURE). ;
   ;            RESULT WRITTEN BACK OVER ZP_PTR_1.       ;
   ;-----------------------------------------------------;
   ; ctr @ X: iteration counter                          ;
   ; top @ r2-r2+2: dividend (X in X/Y)                  ;
   ; bot @ r4-r4+2: divisor (Y in X/Y)                   ;
   ; rem @ r6-r6+2: remainder                            ;
   ; neg @ r8: if result is negative                     ;
   ;-----------------------------------------------------;

   ; setup iteration counter
   ldx #24 ; ctr

   ; zero out rem and Y
   lda #0
   sta r6   ; rem_L
   sta r6+1 ; rem_M
   sta r6+2 ; rem_H
   tay ; set Y to zero

   ; load remainder/divisor values into r0/r1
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

   ; check for division by zero
   lda r4 ; bot_L
   ora r4+1 ; bot_M
   ora r4+2 ; bot_H
   bne @check_ok
   lda #1 ; failure
   rts

@check_ok:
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
   ; shift dividend; high bit moves into carry
   asl r2   ; top_L
   rol r2+1 ; top_M
   rol r2+2 ; top_H
   ; store shifted bit into remainder
   rol r6   ; rem_L
   rol r6+1 ; rem_M
   rol r6+2 ; rem_H

   ;--------------------;
   ; check if bot < rem ;
   ;--------------------;
   ; first check high byte
   lda r6+2 ; rem_H
   cmp r4+2 ; bot_H
   bcc @it_check ; rem_H < bot_H
   bne @sub_bot_from_rem ; rem_H > bot_H

   ; check middle byte
   lda r6+1 ; rem_M
   cmp r4+1 ; bot_M
   bcc @it_check ; rem_M < bot_M
   bne @sub_bot_from_rem ; rem_M > bot_M

   ; check low byte
   lda r6 ; rem_L
   cmp r4 ; bot_L
   bcc @it_check ; rem_L < bot_L

@sub_bot_from_rem:
   sec
   lda r6 ; rem_L
   sbc r4 ; bot_L
   sta r6 ; rem_L
   ;
   lda r6+1 ; rem_M
   sbc r4+1 ; bot_M
   sta r6+1 ; rem_M
   ;
   lda r6+2 ; rem_H
   sbc r4+2 ; bot_H
   sta r6+2 ; rem_H

@it_check:
   dex ; ctr--
   bne @it_loop

   ; check if `res` needs to be flipped
   lda r8 ; neg
   cmp #0
   bne @neg_result ; result is negative
   ; else: result is positive
   jmp @return

@neg_result:
   ldy #0
   ;
   lda r6 ; rem_L
   eor #$FF
   clc
   adc #1
   sta r6 ; rem_L
   ; byte 2
   lda r6+1 ; rem_M
   eor #$FF
   adc #0
   sta r6+1 ; rem_M
   ; byte 3
   lda r6+2 ; rem_H
   eor #$FF
   adc #0
   sta r6+2 ; rem_H

@return:
   ; store result back into ZP_PTR_1
   ldy #0
   lda r6 ; rem_L
   sta (ZP_PTR_1),y
   iny
   lda r6+1 ; rem_M
   sta (ZP_PTR_1),y
   iny
   lda r6+2 ; rem_H
   sta (ZP_PTR_1),y

   lda #0 ; success
   rts

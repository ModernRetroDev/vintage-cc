;[BUILTIN-BLOCK-START]
_modulus_equals__u24:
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
   ;-----------------------------------------------------;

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
   ; setup iteration counter
   ldx #24 ; ctr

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
   lda r6 ; bot_L
   cmp r4 ; rem_L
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

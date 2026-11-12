;[BUILTIN-BLOCK-START]
_divide_equals__u24:
   ;-----------------------------------------------------;
   ; Returns the quotient of ZP1 / ZP2.                  ;
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = DIVIDEND (VALUE BEING DIVIDED).          ;
   ; ZP_PTR_2 = DIVISIOR (VALUE TO DIVIDE BY).           ;
   ;-----------------------------------------------------;
   ; ON RETURN: A = 0 ON SUCCESS, 1 IF DIVISIOR IS ZERO  ;
   ;            (ZP_PTR_1 IS LEFT UNCHANGED ON FAILURE). ;
   ;            RESULT WRITTEN BACK OVER ZP_PTR_1.       ;
   ;-----------------------------------------------------;
   ; ctr @ X: iteration counter                          ;
   ; num @ r2-r2+2: dividend (X in X/Y)                  ;
   ; div @ r4-r4+2: divisor (Y in X/Y)                   ;
   ; rem @ r6-r6+2: remainder                            ;
   ; quo @ r8-r8+2: quotient                             ;
   ;-----------------------------------------------------;

   ; zero out rem, quo and Y
   lda #0
   sta r6   ; rem_L
   sta r6+1 ; rem_M
   sta r6+2 ; rem_H
   sta r8   ; quo_L
   sta r8+1 ; quo_M
   sta r8+2 ; quo_H
   tay ; set Y to zero

   ; load dividend/divisor values into r2/r4
   lda (ZP_PTR_1),y
   sta r2 ; num_L
   lda (ZP_PTR_2),y
   sta r4 ; div_L
   ;
   iny
   lda (ZP_PTR_1),y
   sta r2+1 ; num_M
   lda (ZP_PTR_2),y
   sta r4+1 ; div_M
   ;
   iny
   lda (ZP_PTR_1),y
   sta r2+2 ; num_H
   lda (ZP_PTR_2),y
   sta r4+2 ; div_H

   ; check for division by zero
   lda r4 ; div_L
   ora r4+1 ; div_M
   ora r4+2 ; div_H
   bne @check_ok
   lda #1 ; failure
   rts

@check_ok:
   ; setup iteration counter
   ldx #24 ; ctr

@it_loop:
   ; shift dividend; high bit moves into carry
   asl r2   ; num_L
   rol r2+1 ; num_M
   rol r2+2 ; num_H
   ; store shifted bit into remainder
   rol r6   ; rem_L
   rol r6+1 ; rem_M
   rol r6+2 ; rem_H
   bcs @sub_div ; remainder overflowed; always >= div

   ;---------------------;
   ; check if div <= rem ;
   ;---------------------;
   ; first check high byte
   lda r6+2 ; rem_H
   cmp r4+2 ; div_H
   bcc @rot_quo ; rem_H < div_H
   bne @sub_div ; rem_H > div_H

   ; check middle byte
   lda r6+1 ; rem_M
   cmp r4+1 ; div_M
   bcc @rot_quo ; rem_M < div_M
   bne @sub_div ; rem_M > div_M

   ; check low byte
   lda r6 ; rem_L
   cmp r4 ; div_L
   bcc @rot_quo ; rem_L < div_L

@sub_div:
   sec
   lda r6 ; rem_L
   sbc r4 ; div_L
   sta r6 ; rem_L
   ;
   lda r6+1 ; rem_M
   sbc r4+1 ; div_M
   sta r6+1 ; rem_M
   ;
   lda r6+2 ; rem_H
   sbc r4+2 ; div_H
   sta r6+2 ; rem_H
   sec ; quotient bit is 1

@rot_quo:
   rol r8   ; quo_L; build quotient, MSB first
   rol r8+1 ; quo_M
   rol r8+2 ; quo_H

   dex ; ctr--
   bne @it_loop

   ; store result back into ZP_PTR_1
   ldy #0
   lda r8 ; quo_L
   sta (ZP_PTR_1),y
   iny
   lda r8+1 ; quo_M
   sta (ZP_PTR_1),y
   iny
   lda r8+2 ; quo_H
   sta (ZP_PTR_1),y

   lda #0 ; success
   rts

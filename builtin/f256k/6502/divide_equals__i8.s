;[BUILTIN-BLOCK-START]
_divide_equals__i8:
   ;-----------------------------------------------------;
   ; Returns the quotient of A / Y .                     ;
   ;-----------------------------------------------------;
   ; A = DIVIDEND (VALUE BEING DIVIDED).                 ;
   ; Y = DIVISIOR (VALUE TO DIVIDE BY).                  ;
   ;-----------------------------------------------------;
   ; ON RETURN: A = 0 ON SUCCESS, 1 IF DIVISIOR IS ZERO  ;
   ;            (X IS UNDEFINED ON FAILURE).             ;
   ;            X = QUOTIENT ON SUCCESS.                 ;
   ;-----------------------------------------------------;
   ; ctr @ X: iteration counter                          ;
   ; num @ r0: dividend                                  ;
   ; div @ r1: divisor                                   ;
   ; quo @ r2: quotient                                  ;
   ; neg @ r3: if result is negative                     ;
   ;-----------------------------------------------------;
   ; check for division by zero
   cpy #0
   bne @check_ok
   lda #1 ; failure
   rts

@check_ok:
   sta r0 ; num
   sty r1 ; div

   ; setup iteration counter
   ldx #8 ; ctr

   ; determine if result is negative
   and #$80
   sta r3 ; neg
   tya
   and #$80
   eor r3 ; neg
   sta r3 ; neg; result is negative if non-zero

   ; check if `num` needs to be flipped
   lda r0 ; num
   bpl @check_div ; positive; don't flip
   eor #$FF
   clc
   adc #1
   sta r0 ; num

@check_div:
   ; check if `div` needs to be flipped
   lda r1 ; div
   bpl @pre_loop ; positive; don't flip
   eor #$FF
   clc
   adc #1
   sta r1 ; div

@pre_loop:
   lda #0 ; zero out remainder
   sta r2 ; quo
@it_loop:
   asl r0 ; shift dividend; bit moves into carry
   rol ; shift remainder left; dividend bit moves in
   bcs @sub_div ; remainder overflowed; always >= div
   cmp r1
   bcc @rot_quo ; rem < div; quotient bit is 0

@sub_div:
   sec
   sbc r1 ; rem - div
   sec ; quotient bit is 1

@rot_quo:
   rol r2 ; build quotient, MSB first

   dex ; ctr--
   bne @it_loop

   ; check if `quo` needs to be flipped
   ldx r2 ; quo -> X
   lda r3 ; neg
   cmp #0
   bne @neg_result ; result is negative
   ; else: result is positive
   lda #0 ; success
   ; X contains the quotient
   rts

@neg_result:
   txa
   eor #$FF
   clc
   adc #1
   tax ; X contains the quotient
   lda #0 ; success
   rts

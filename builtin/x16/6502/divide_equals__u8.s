;[BUILTIN-BLOCK-START]
_divide_equals__u8:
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
   ;-----------------------------------------------------;
   ; check for division by zero
   cpy #0
   bne @check_ok
   lda #1 ; failure
   rts

@check_ok:
   sta r0 ; num
   sty r1 ; div
   lda #0 ; rem
   sta r2 ; quo

   ; setup iteration counter
   ldx #8 ; ctr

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

   ldx r2 ; quo -> X
   lda #0 ; success
   ; X contains the quotient
   rts

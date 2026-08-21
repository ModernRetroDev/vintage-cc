;[BUILTIN-BLOCK-START]
_modulus_equals__u8:
   ;-----------------------------------------------------;
   ; Returns the remainder of A / X .                    ;
   ;-----------------------------------------------------;
   ; A = DIVIDEND (VALUE BEING DIVIDED).                 ;
   ; Y = DIVISIOR (VALUE TO DIVIDE BY).                  ;
   ;-----------------------------------------------------;
   ; ctr @ X: iteration counter                          ;
   ; rem @ r0: remainder                                 ;
   ; div @ r1: divisor                                   ;
   ;-----------------------------------------------------;
   sta r0 ; rem
   sty r1 ; div
   lda #0

   ; setup iteration counter
   ldx #8 ; ctr

@it_loop:
   asl r0 ; shift dividend; bit moves into carry
   rol ; shift dividend left;

   cmp r1
   bcc @it_check ; rem < div
   sec
   sbc r1 ; rem - div

@it_check:
   dex ; ctr--
   bne @it_loop

   ; A contains the remainder
   rts

;REQUIRES  div_by_10__u8
;REQUIRES  mul_by_10__u8
;
;[BUILTIN-BLOCK-START]
_print__u8:
   ;-----------------------------------------------------;
   ; A = STARTS WITH NUMBER TO BE PRINTED                ;
   ;-----------------------------------------------------;
   ; r2 = v_0                                            ;
   ; r3 = v_F                                            ;
   ; r4 = v_trunc                                        ;
   ; r5 = n_digits                                       ;
   ; r6... = digits                                      ;
   ;-----------------------------------------------------;
   sta r2 ; v_0
   lda #0
   sta r5 ; n_digits

_print__u8__build_loop_check:
   lda r2 ; v_0
   cmp #0
   beq _print__u8__show

_print__u8__build_loop:
   ; A contains v_0
   jsr _div_by_10__u8
   sta r3 ; v_F
   jsr _mul_by_10__u8
   sta r4 ; v_trunc
   lda r2 ; v_0
   sec
   sbc r4 ; v_0 - v_trunc
   ; A, now contains the remainder; store the digit; increment n_digits
   ldx r5 ; n_digits
   sta r6,X ; digits
   inx
   stx r5 ; n_digits

   ; now set v_0 = v_F
   lda r3 ; v_F
   sta r2 ; v_0

   jmp _print__u8__build_loop_check

_print__u8__show:
   lda r5 ; n_digits
   cmp #0
   bne _print__u8__show_nonzero
   ; else: value is zero
   lda #$30 ; `0`
   jsr CHROUT
   rts

_print__u8__show_nonzero:
   ldx r5 ; n_digits
   dex ; X -= 1

   ; load the digit value (reverse order)
   lda r6,X ; digits 

   clc ; clear carry
   adc #$30 ; point to 0 + value
   jsr CHROUT

   ; check if X == 0
   txa
   sta r5 ; n_digits
   cmp #0
   bne _print__u8__show_nonzero
   ; else: last digit printed
   rts

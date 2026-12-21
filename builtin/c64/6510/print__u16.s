;REQUIRES  div_by_10__u16
;REQUIRES  mul_by_10__u16
;
;[BUILTIN-BLOCK-START]
_print__u16:
   ;-----------------------------------------------------;
   ; X = LOW BYTE NUMBER TO BE PRINTED                   ;
   ; Y = HIGH BYTE NUMBER TO BE PRINTED                  ;
   ;-----------------------------------------------------;
   ; r3 = v_0                                            ;
   ; r4 = v_F                                            ;
   ; r5 = v_trunc                                        ;
   ; r6 = n_digits                                       ;
   ; r7... = digits                                      ;
   ;-----------------------------------------------------;
   stx r3L ; v_0_L
   sty r3H ; v_0_H
   lda #0
   sta r6 ; n_digits

_print__u16__build_loop_check:
   lda r3H ; v_0_H
   cmp #0
   bne _print__u16__build_loop
   lda r3L
   cmp #0
   beq _print__u16__show

_print__u16__build_loop:
   ; load r3L,r3H into A and X, respectively
   lda r3L ; v_0_L
   ldx r3H ; v_0_H
   jsr _div_by_10__u16

   sta r4L ; v_F_L
   stx r4H ; v_F_H

   jsr _mul_by_10__u16
   ; `A,X` now contains the truncated value
   sta r5L ; v_trunc_L

   ; calculate: v_0 - v_trunc (low byte only)
   sec
   lda r3L ; v_0_L
   sbc r5L ; v_trunc_L

   ; A, now contains the remainder; store the digit; increment n_digits
   ldx r6 ; n_digits
   sta r7,X ; digits
   inx
   stx r6 ; n_digits

   ; now set v_0 = v_F
   lda r4L ; v_F_L
   sta r3L ; v_0_L
   lda r4H ; v_F_H
   sta r3H ; v_0_H

   jmp _print__u16__build_loop_check

_print__u16__show:
   lda r6 ; n_digits
   cmp #0
   bne _print__u16__show_nonzero
   ; else: value is zero
   lda #$30 ; `0`
   jsr CHROUT
   lda #0 ; success
   rts

_print__u16__show_nonzero:
   ldx r6 ; n_digits
   dex ; X -= 1

   ; load the digit value (reverse order)
   lda r7,X ; digits 

   clc ; clear carry
   adc #$30 ; point to 0 + value
   jsr CHROUT

   ; check if X == 0
   txa
   sta r6 ; n_digits
   cmp #0
   bne _print__u16__show_nonzero
   ; else: last digit printed
   lda #0 ; success
   rts

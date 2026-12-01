;REQUIRES  div_by_10__u24
;REQUIRES  mul_by_10__u24
;
;[BUILTIN-BLOCK-START]
_print__u24:
   ;-----------------------------------------------------;
   ; X = LOW BYTE NUMBER TO BE PRINTED                   ;
   ; Y = MID BYTE NUMBER TO BE PRINTED                   ;
   ; A = HIGH BYTE NUMBER TO BE PRINTED                  ;
   ;-----------------------------------------------------;
   ; r4H = n_digits                                      ;
   ; calc @ r0-r0+2: calculation value                   ;
   ; val0 @ r5-r5+2: initial value                       ;
   ; valF @ r6H-r6H+2: final value                       ;
   ; digits @ r8...                                      ;
   ;-----------------------------------------------------;
   ; store initial value into val0
   stx r5   ; val0_L
   sty r5+1 ; val0_M
   sta r5+2 ; val0_H
   lda #0
   sta r4H ; n_digits

_print__u24__build_loop_check:
   lda r5+2 ; val0_H
   cmp #0
   bne _print__u24__build_loop
   lda r5+1 ; val0_M
   cmp #0
   bne _print__u24__build_loop
   lda r5 ; val0_L
   cmp #0
   beq _print__u24__show

_print__u24__build_loop:
   ; load val0 into r0
   lda r5   ; val0_L
   sta r0   ; calc_L
   lda r5+1 ; val0_M
   sta r0+1 ; calc_M
   lda r5+2 ; val0_H
   sta r0+2 ; calc_H
   jsr _div_by_10__u24 ; operates on r0-r0+2; result in place

   ; copy value from `calc` -> `valF`
   lda r0    ; calc_L
   sta r6H   ; valF_L
   lda r0+1  ; calc_M
   sta r6H+1 ; valF_M
   lda r0+2  ; calc_H
   sta r6H+2 ; valF_H

   jsr _mul_by_10__u24 ; operates on r0-r0+2; result in place
   ; `calc` now contains the truncated value

   ; calculate: val0_L - trnc_L (low byte only)
   sec
   lda r5 ; val0_L
   sbc r0 ; trnc_L

   ; A, now contains the remainder; store the digit; increment n_digits
   ldx r4H ; n_digits
   sta r8,X ; digits
   inx
   stx r4H ; n_digits

   ; copy value from `valF` -> `val0`
   lda r6H   ; valF_L
   sta r5    ; val0_L
   lda r6H+1 ; valF_M
   sta r5+1  ; val0_L
   lda r6H+2 ; valF_H
   sta r5+2  ; val0_L

   bra _print__u24__build_loop_check

_print__u24__show:
   lda r4H ; n_digits
   cmp #0
   bne _print__u24__show_nonzero
   ; else: value is zero
   lda #$30 ; `0`
   jsr CHROUT
   lda #0 ; success
   rts

_print__u24__show_nonzero:
   ldx r4H ; n_digits
   dex ; X -= 1

   ; load the digit value (reverse order)
   lda r8,X ; digits 

   clc ; clear carry
   adc #$30 ; point to 0 + value
   jsr CHROUT

   ; check if X == 0
   txa
   sta r4H ; n_digits
   cmp #0
   bne _print__u24__show_nonzero
   ; else: last digit printed
   lda #0 ; success
   rts

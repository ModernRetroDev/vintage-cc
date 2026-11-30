;[BUILTIN-BLOCK-START]
_eval_lt__i24:
   ;-----------------------------------------------------;
   ; Calculates v0 < v1                                  ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, r0, r1, r2                           ;
   ;-----------------------------------------------------;
   ; v0  (r0L-r1L) = First value.                        ;
   ; v1  (r1H-r2H) = Second value.                       ;
   ; msb (r3)     = Sign bit of v0.                      ;
   ;-----------------------------------------------------;
   ; check if both have the same sign bit
   lda r0+2
   and #$80 ; keep only MSB
   sta r3
   lda r1H+2
   and #$80 ; keep only MSB
   cmp r3
   beq _eval_lt__i24__std ; sign bits are the same
   ; else: sign bits differ
   lda r0+2
   and #$80 ; keep only MSB
   cmp #0
   bne _eval_lt__i24__true ; sign bit set for v0; thus v0 < v1
   ; else: v0 > v1
   lda #0
   rts

_eval_lt__i24__std:
   ; calculate v1 - v0
   sec
   ; byte 1
   lda r1H ; v1_L
   sbc r0  ; v0_L
   sta r3
   ; byte 2
   lda r1H+1 ; v1_M
   sbc r0+1 ; v0_M
   sta r3+1
   ; byte 3
   lda r1H+2 ; v1_H
   sbc r0+2  ; v0_H
   sta r3+2
   and #$80 ; keep only MSB
   cmp #0
   bne _eval_lt__i24__false ; sign bit not set for result; v1 >= v0
   ; else check if v0 == v1
   lda r3+2
   cmp #0
   bne _eval_lt__i24__true
   lda r3+1
   cmp #0
   bne _eval_lt__i24__true
   lda r3
   cmp #0
   bne _eval_lt__i24__true

_eval_lt__i24__false:
   lda #0
   rts

_eval_lt__i24__true:
   lda #1
   rts

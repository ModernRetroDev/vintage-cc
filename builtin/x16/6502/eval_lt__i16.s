;[BUILTIN-BLOCK-START]
_eval_lt__i16:
   ;-----------------------------------------------------;
   ; Calculates v0 < v1                                  ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, r0, r1, r2                           ;
   ;-----------------------------------------------------;
   ; v0  (r0) = First value.                             ;
   ; v1  (r1) = Second value.                            ;
   ; msb (r2) = Sign bit of v0.                          ;
   ;-----------------------------------------------------;
   ; check if both have the same sign bit
   lda r0H
   and #$80 ; keep only MSB
   sta r2
   lda r1H
   and #$80 ; keep only MSB
   cmp r2
   beq _eval_lt__i16__std ; sign bits are the same
   ; else: sign bits differ
   lda r0H
   and #$80 ; keep only MSB
   cmp #0
   bne _eval_lt__i16__true ; sign bit is set for v0; thus v0 < v1
   ; else: v0 > v1
   lda #0
   rts

_eval_lt__i16__std:
   ; calculate v1 - v0
   sec
   lda r1L ; v1L
   sbc r0L ; v0L
   sta r2L
   lda r1H ; v1H
   sbc r0H ; v0H
   sta r2H
   and #$80 ; keep only MSB
   cmp #0
   bne _eval_lt__i16__false ; sign bit not set for result; v0 >= v1
   ; else check if v0 == v1
   lda r2L
   cmp #0
   bne _eval_lt__i16__true
   lda r2H
   cmp #0
   bne _eval_lt__i16__true

_eval_lt__i16__false:
   lda #0
   rts

_eval_lt__i16__true:
   lda #1
   rts

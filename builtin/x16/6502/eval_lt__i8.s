;[BUILTIN-BLOCK-START]
_eval_lt__i8:
   ;-----------------------------------------------------;
   ; Calculates v0 < v1                                  ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, r0                                   ;
   ;-----------------------------------------------------;
   ; v0 (A) = First value.                               ;
   ; v1 (X) = Second value.                              ;
   ;-----------------------------------------------------;
   ; check if both have the same sign bit
   tay ; store v0 in Y
   and #$80 ; keep only MSB
   sta r0
   txa
   and #$80 ; keep only MSB
   cmp r0
   beq _eval_lt__i8__std ; sign bits are the same
   ; else: sign bits differ
   tya
   and #$80 ; keep only MSB
   cmp #0
   beq _eval_lt__i8__false ; sign bit not set for v0; v0 > v1
   ; else: v0 < v1
   lda #1
   rts

_eval_lt__i8__std:
   ; calculate (X - A) 
   tya
   sec
   sta r0
   txa
   sbc r0
   tax ; X now stores the result

   and #$80 ; keep only MSB
   cmp #0
   bne _eval_lt__i8__false ; sign bit set for result; v0 > v1
   ; check if res == 0
   txa
   cmp #0
   bne _eval_lt__i8__true ; if non-zero this is true

_eval_lt__i8__false:
   lda #0
   rts

_eval_lt__i8__true:
   lda #1
   rts

;[BUILTIN-BLOCK-START]
_eval_gt__i8:
   ;-----------------------------------------------------;
   ; Calculates v0 > v1                                  ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, r0                                   ;
   ;-----------------------------------------------------;
   ; v0 (X) = First value.                               ;
   ; v1 (A) = Second value.                              ;
   ;-----------------------------------------------------;
   ; check if both have the same sign bit
   tay ; store v0 in Y
   and #$80 ; keep only MSB
   sta r0
   txa
   and #$80 ; keep only MSB
   cmp r0
   beq _eval_gt__i8__std ; sign bits are the same
   ; else: sign bits differ
   tya
   and #$80 ; keep only MSB
   cmp #0
   beq _eval_gt__i8__false ; sign bit set for v0; v0 < v1
   ; else: v0 > v1
   lda #1
   rts

_eval_gt__i8__std:
   ; calculate (X - A) 
   tya
   sec
   sta r0
   txa
   cmp r0

   beq _eval_gt__i8__false ; v0 == v1
   bcc _eval_gt__i8__false ; v1 >= v0
   ; else v0 > v1
   lda #1
   rts

_eval_gt__i8__false:
   lda #0
   rts

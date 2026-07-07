;[BUILTIN-BLOCK-START]
_eval_nzero__u8:
   ;-----------------------------------------------------;
   ; Calculates v0 != 0                                  ;
   ;-----------------------------------------------------;
   ; v0 (A) = The value to check.                        ;
   ;-----------------------------------------------------;
   cmp #0
   bne _eval_nzero__u8__true
   lda #0
   rts

_eval_nzero__u8__true:
   lda #1
   rts

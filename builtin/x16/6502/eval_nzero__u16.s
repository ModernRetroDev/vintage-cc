;[BUILTIN-BLOCK-START]
_eval_nzero__u16:
   ;-----------------------------------------------------;
   ; Calculates v0 != 0                                  ;
   ;-----------------------------------------------------;
   ; v0L (A) = LOW BYTE OF VALUE TO CHECK                ;
   ; v0H (X) = HIGH BYTE OF VALUE TO CHECK               ;
   ;-----------------------------------------------------;
   cmp #0
   bne _eval_nzero__u16__true
   ; else: check high byte
   txa
   cmp #0
   bne _eval_nzero__u16__true
   ; else: value is zero
   lda #0
   rts

_eval_nzero__u16__true:
   lda #1
   rts

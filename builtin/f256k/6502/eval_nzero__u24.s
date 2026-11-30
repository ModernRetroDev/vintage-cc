;[BUILTIN-BLOCK-START]
_eval_nzero__u24:
   ;-----------------------------------------------------;
   ; Calculates v0 != 0                                  ;
   ;-----------------------------------------------------;
   ; v0L (A) = LOW BYTE OF VALUE TO CHECK                ;
   ; v0M (X) = MIDDLE BYTE OF VALUE TO CHECK             ;
   ; v0H (Y) = HIGH BYTE OF VALUE TO CHECK               ;
   ;-----------------------------------------------------;
   cmp #0
   bne _eval_nzero__u24__true
   ; else: check middle byte
   txa
   cmp #0
   bne _eval_nzero__u24__true
   ; else: check high byte
   tya
   cmp #0
   bne _eval_nzero__u24__true
   ; else: value is zero
   lda #0
   rts

_eval_nzero__u24__true:
   lda #1
   rts

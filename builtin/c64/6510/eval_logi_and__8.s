;[BUILTIN-BLOCK-START]
_eval_logi_and__8:
   ;-----------------------------------------------------;
   ; X = CONTAINS VALUE ONE (LHS).                       ;
   ; Y = CONTAINS VALUE TWO (RHS).                       ;
   ;-----------------------------------------------------;
   ; compare LHS value against zero
   cpx #0
   beq @is_false
   ; compare RHS value against zero
   cpy #0
   beq @is_false
   ; else: they are both non-zero
   lda #1
   rts
@is_false:
   lda #0
   rts

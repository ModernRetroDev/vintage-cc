;[BUILTIN-BLOCK-START]
_eval_logi_or__8:
   ;-----------------------------------------------------;
   ; Determines if either of two numbers are non-zero.   ;
   ;-----------------------------------------------------;
   ; X = CONTAINS VALUE ONE (LHS).                       ;
   ; Y = CONTAINS VALUE TWO (RHS).                       ;
   ;-----------------------------------------------------;
   ; compare LHS value against zero
   cpx #0
   beq @eval_rhs
   ; lhs is non-zero
   lda #1
   rts
@eval_rhs:
   cpy #0
   beq @is_false
   ; rhs is non-zero
   lda #1
   rts
@is_false:
   lda #0
   rts

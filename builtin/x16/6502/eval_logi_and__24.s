;[BUILTIN-BLOCK-START]
_eval_logi_and__24:
   ;-----------------------------------------------------;
   ; Determines if two numbers are both non-zero.        ;
   ;-----------------------------------------------------;
   ; lhs  (r0) = first value (24bit).                    ;
   ; rhs  (r2) = second value (24bit).                   ;
   ;-----------------------------------------------------;
   lda r0 ; lhs_L
   cmp #0
   bne @check_rhs
   lda r0+1 ; lhs_M
   cmp #0
   bne @check_rhs
   lda r0+2 ; lhs_H
   cmp #0
   beq @is_false

@check_rhs:
   lda r2 ; rhs_L
   cmp #0
   bne @is_true
   lda r2+1 ; rhs_M
   cmp #0
   bne @is_true
   lda r2+2 ; rhs_H
   cmp #0
   beq @is_false

@is_true:
   lda #1
   rts

@is_false:
   lda #0
   rts

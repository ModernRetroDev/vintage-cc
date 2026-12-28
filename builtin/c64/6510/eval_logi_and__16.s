;[BUILTIN-BLOCK-START]
_eval_logi_and__16:
   ;-----------------------------------------------------;
   ; Determines if two numbers are both non-zero.        ;
   ;-----------------------------------------------------;
   ; lhs  (r0) = first value (16bit).                    ;
   ; rhs  (r1) = second value (16bit).                   ;
   ;-----------------------------------------------------;
   lda r0L ; lhs_L
   cmp #0
   bne @check_rhs
   lda r0H ; lhs_H
   cmp #0
   beq @is_false

@check_rhs:
   lda r1L ; rhs_L
   cmp #0
   bne @is_true
   lda r1H ; rhs_H
   cmp #0
   beq @is_false

@is_true:
   lda #1
   rts

@is_false:
   lda #0
   rts

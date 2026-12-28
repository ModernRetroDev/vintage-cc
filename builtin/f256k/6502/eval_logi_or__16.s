;[BUILTIN-BLOCK-START]
_eval_logi_or__16:
   ;-----------------------------------------------------;
   ; Determines if either of two numbers are non-zero.   ;
   ;-----------------------------------------------------;
   ; lhs  (r0) = first value (16bit).                    ;
   ; rhs  (r1) = second value (16bit).                   ;
   ;-----------------------------------------------------;
   lda r0L ; lhs_L
   cmp #0
   bne @is_true
   ;
   lda r0H ; lhs_H
   cmp #0
   bne @is_true

   lda r1L ; rhs_L
   cmp #0
   bne @is_true
   ;
   lda r1H ; rhs_H
   cmp #0
   bne @is_true

   ; else: its false
   lda #0
   rts

@is_true:
   lda #1
   rts

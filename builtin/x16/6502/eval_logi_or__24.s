;[BUILTIN-BLOCK-START]
_eval_logi_or__24:
   ;-----------------------------------------------------;
   ; Determines if either of two numbers are non-zero.  ;
   ;-----------------------------------------------------;
   ; lhs  (r0) = first value (24bit).                    ;
   ; rhs  (r2) = second value (24bit).                   ;
   ;-----------------------------------------------------;
   lda r0 ; lhs_L
   cmp #0
   bne @is_true
   ;
   lda r0+1 ; lhs_M
   cmp #0
   bne @is_true
   ;
   lda r0+2 ; lhs_H
   cmp #0
   bne @is_true

   lda r2 ; rhs_L
   cmp #0
   bne @is_true
   ;
   lda r2+1 ; rhs_M
   cmp #0
   bne @is_true
   ;
   lda r2+2 ; rhs_H
   cmp #0
   bne @is_true

   ; else: its false
   lda #0
   rts

@is_true:
   lda #1
   rts

;[BUILTIN-BLOCK-START]
_setout__file:
   ; change the default output to a file write
   ;-------------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO FILE PTR TO BE SET AS DEFAULT.   ;
   ;-------------------------------------------------------;
   lda ZP_PTR_1
   sta ZP_PTR_2
   lda ZP_PTR_1+1
   sta ZP_PTR_2+1

   ldy #0
   lda (ZP_PTR_2),y
   sta ZP_PTR_1
   iny
   lda (ZP_PTR_2),y
   sta ZP_PTR_1+1
   ; ZP_PTR_1 now points to `FILE` header

   ; make sure `FILE` was open before changing the output
   ldy #6
   lda (ZP_PTR_1),y
   cmp #1
   bne @error

   ; make sure `FILE` was opened in write mode
   ldy #0
   lda (ZP_PTR_1),y
   cmp #1
   bne @error

   ; load channel number into A
   ldy #2
   lda (ZP_PTR_1),y
   tax
   jsr CHKOUT
   lda #0 ; error = FALSE
   rts

@error:
   lda #1 ; error = TRUE
   rts
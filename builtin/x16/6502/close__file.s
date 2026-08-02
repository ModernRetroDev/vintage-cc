;[BUILTIN-BLOCK-START]
_close__file:
   ; close an open file
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO A FILE PTR TO BE CLOSED.       ;
   ;-----------------------------------------------------;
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

   ; make sure `FILE` was open before allowing it to close
   ldy #6
   lda (ZP_PTR_1),y
   cmp #1
   bne _close__file__error
   ; else: file was open; set as closed
   ; set file `is_open` to `FALSE`
   lda #0
   sta (ZP_PTR_1),y

   ldy #4
   lda #1
   sta (ZP_PTR_1),y

   ; load channel number into A
   ldy #2
   lda (ZP_PTR_1),y
   jsr CLOSE

   lda #0 ; error = FALSE
   rts

_close__file__error:
   lda #1 ; error = TRUE
   rts
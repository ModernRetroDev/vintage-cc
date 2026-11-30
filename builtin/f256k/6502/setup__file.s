;[BUILTIN-BLOCK-START]
_setup__file:
   ; configure a file (prior to opening)
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO A FILE PTR TO BE CONFIGURED.   ;
   ; ZP_PTR_2 = POINTS TO A STRING PTR USED FOR FNAME.   ;
   ; fmode @ r0: file mode (0 = read, 1 = write)         ;
   ; fchan @ r1: file channel (unused on F256; the       ;
   ;         kernel assigns the stream on open)          ;
   ;-----------------------------------------------------;
   ; Get the location pointed to by the file pointer     ;
   ; (save it to ZP_PTR_1)                               ;
   ;-----------------------------------------------------;
   lda ZP_PTR_1
   sta ZP_PTR_3
   lda ZP_PTR_1+1
   sta ZP_PTR_3+1

   ldy #0
   lda (ZP_PTR_3),y
   sta ZP_PTR_1
   iny
   lda (ZP_PTR_3),y
   sta ZP_PTR_1+1
   ;-----------------------------------------------------;
   ; Get the location pointed to by the str8 pointer     ;
   ; (save it to ZP_PTR_2)                               ;
   ;-----------------------------------------------------;
   lda ZP_PTR_2
   sta ZP_PTR_3
   lda ZP_PTR_2+1
   sta ZP_PTR_3+1

   ldy #0
   lda (ZP_PTR_3),y
   sta ZP_PTR_2
   iny
   lda (ZP_PTR_3),y
   sta ZP_PTR_2+1

   ; ... f.mode = r0 (fmode)
   ldy #0
   lda r0
   sta (ZP_PTR_1),y
   ; ... f.drive = KERNEL_FILE_OPEN_DRIVE__SD_CARD
   iny
   lda #KERNEL_FILE_OPEN_DRIVE__SD_CARD
   sta (ZP_PTR_1),y
   ; ... f.stream = 0
   iny
   lda #0
   sta (ZP_PTR_1),y
   ; ... f.status = 0
   iny
   lda #0
   sta (ZP_PTR_1),y
   ; ... f.name = ...
   iny
   lda ZP_PTR_2
   sta (ZP_PTR_1),y
   iny
   lda ZP_PTR_2+1
   sta (ZP_PTR_1),y
   rts

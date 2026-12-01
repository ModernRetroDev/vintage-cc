;[BUILTIN-BLOCK-START]
_open__file:
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO FILE PTR TO BE OPENED.         ;
   ;-----------------------------------------------------;
   ; CLOBBERS ZP_PTR_2, ZP_PTR_3, and ZP_PTR_4.          ;
   ;-----------------------------------------------------;
   ;-----------------------------------------------------;
   ; READ PORT: invalidate the readchar look-ahead byte
   stz VINTAGE_IN_PENDING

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

   ; make sure `FILE` was not open before opening
   ldy #6
   lda (ZP_PTR_1),y
   cmp #0
   bne _open__file__error

   ; set ZP_PTR_2 to point to the header for the str8 filename
   ldy #04
   lda (ZP_PTR_1),y
   sta ZP_PTR_2
   iny
   lda (ZP_PTR_1),y
   sta ZP_PTR_2+1

   ; ZP_PTR_2 now points to the str8 filename header

   ; save a copy of the str8 pointer in ZP_PTR_3
   clc
   lda ZP_PTR_2
   adc #06 ; skip over: str_type (1), length (2), allocated (2), and elemsize (1)
   sta ZP_PTR_3
   lda ZP_PTR_2+1
   adc #0
   sta ZP_PTR_3+1
   ; ZP_PTR_3 now points to the str8 ptr_to_data field

   ; dereference ptr_to_data; store the data start in the file_open fname
   ldy #0
   lda (ZP_PTR_3),y
   sta KERNEL_ARGS_FILE_OPEN_FNAME
   iny
   lda (ZP_PTR_3),y
   sta KERNEL_ARGS_FILE_OPEN_FNAME+1
   ; KERNEL_ARGS_FILE_OPEN_FNAME; now stores the pointer to data start

   ; load str8 length from ZP_PTR_2
   ldy #1
   lda (ZP_PTR_2),y
   sta KERNEL_ARGS_FILE_OPEN_FNAME_LEN

   ; set the file_open cookie
   lda #$FF
   sta KERNEL_ARGS_FILE_OPEN_COOKIE
   
   ;-----------------------------------------------------;
   ; Set the drive and mode of the file to be opened     ;
   ;-----------------------------------------------------;
   ; set the file_open mode
   ldy #0
   lda (ZP_PTR_1),y
   sta KERNEL_ARGS_FILE_OPEN_MODE

   ; set the file_open drive #
   iny
   lda (ZP_PTR_1),y
   sta KERNEL_ARGS_FILE_OPEN_DRIVE

   ;-----------------------------------------------------;
   ; Open the file                                       ;
   ;-----------------------------------------------------;
   jsr KERNEL_FN_FILE_OPEN
   bcs _open__file__error
   ; else file was opened okay
   bra _open__file__okay
   ;
_open__file__error:
   lda #$01
   sta VINTAGE_HAS_ERROR
   rts
   ;
_open__file__okay:
   ; save stream
   ldy #2
   sta (ZP_PTR_1),y
   ;
_open__file__wait_loop:
   jsr KERNEL_FN_NEXT_EVENT
   ; keep looping until we get an event
   bcs _open__file__wait_loop

   lda VINTAGE_NEXT_EVENT
   ;
   cmp #KERNEL_EVENT_FILE__OPENED
   beq _open__file__okay_out
   ;
   cmp #KERNEL_EVENT_FILE__ERROR
   beq _open__file__error
   ;
   bra _open__file__wait_loop
   ;
_open__file__okay_out:
   lda #0 ; success!
   rts

;[BUILTIN-BLOCK-START]
_equals__slice16_slice16:
   ;-----------------------------------------------------;
   ; Copy a slice header from ZP_PTR_2 to ZP_PTR_1.      ;
   ;-----------------------------------------------------;
   ; Clobbers A, Y, ZP_PTR_3                             ;
   ;-----------------------------------------------------;
   ; src   (ZP_PTR_2) = Source slice.                    ;
   ; dst   (ZP_PTR_1) = Resulting slice.                 ;
   ;-----------------------------------------------------;

   ; set ZP_PTR_1 to point at `dst` slice header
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
   ; ZP_PTR_1 now points to the `src` slice header

   ; set ZP_PTR_2 to point at slice header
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
   ; ZP_PTR_2 now points to the array/slice header

   ;-----------------------------------------------------;
   ; slice headers are (8-bytes) in size and contain:    ;
   ;-----------------------------------------------------;
   ; * array_type (1-byte)                               ;
   ; * length (2-bytes)                                  ;
   ; * alloc (2-bytes)                                   ;
   ; * element size (1-byte)                             ;
   ; * ptr_to_data (2-bytes)                             ;
   ;-----------------------------------------------------;
   ; byte 1
   ldy #0
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; byte 2
   iny
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; byte 3
   iny
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; byte 4
   iny
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; byte 5
   iny
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; byte 6
   iny
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; byte 7
   iny
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; byte 8
   iny
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y

   rts

;[BUILTIN-BLOCK-START]
_slice_all:
   ;-----------------------------------------------------;
   ; Sets a slice to the entire range of a sliceable.    ;
   ;-----------------------------------------------------;
   ; Clobbers A, Y, r0, r1, ZP_PTR_3                     ;
   ;-----------------------------------------------------;
   ; src   (ZP_PTR_2) = Slice is made of this sliceable. ;
   ; dst   (ZP_PTR_1) = Resulting slice.                 ;
   ; len   (r0)       = Length from `src`.               ;
   ; data  (r1)       = ptr_to_data from `src`.          ;
   ;-----------------------------------------------------;

   ; set ZP_PTR_Z to point at array/slice header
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

   ; length and alloc will both be set from `src` len.
   ldy #1
   lda (ZP_PTR_2),y
   sta r0L
   iny
   lda (ZP_PTR_2),y
   sta r0H

   ; ptr_to_data will also be set from `src`.
   ldy #6
   lda (ZP_PTR_2),y
   sta r1L
   iny
   lda (ZP_PTR_2),y
   sta r1H

   ; set ZP_PTR_1 to point at slice header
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
   ; ZP_PTR_1 now points to the slice header

   ; set slice length.
   ldy #1
   lda r0L
   sta (ZP_PTR_1),y
   iny
   lda r0H
   sta (ZP_PTR_1),y

   ; set slice alloc.
   iny
   lda r0L
   sta (ZP_PTR_1),y
   iny
   lda r0H
   sta (ZP_PTR_1),y

   ; set slice ptr_to_data.
   ldy #6
   lda r1L
   sta (ZP_PTR_1),y
   iny
   lda r1H
   sta (ZP_PTR_1),y

   rts

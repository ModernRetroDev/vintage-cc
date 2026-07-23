;[BUILTIN-BLOCK-START]
_slice_to:
   ;-----------------------------------------------------;
   ; Sets a slice using a `to` index.                    ;
   ;-----------------------------------------------------;
   ; Clobbers A, Y, r0, r1, r3, ZP_PTR_3                 ;
   ;-----------------------------------------------------;
   ; src  (ZP_PTR_2) = Slice is made of this sliceable.  ;
   ; dst  (ZP_PTR_1) = Resulting slice.                  ;
   ; to   (r3)       = Slice ending at ind (u16/i16).    ;
   ; toi  (r4H)      = Is `to` index signed?             ;
   ;-----------------------------------------------------;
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

   ;-----------------------------------------------------;
   ; Check if we are dealing with a signed `to` index    ;
   ;-----------------------------------------------------;
   lda r4H ; `toi`
   cmp #1
   bne _slice_to__check_pos ; `to` is unsigned
   ;-----------------------------------------------------;
   ; Check if `to` is a negative value                   ;
   ;-----------------------------------------------------;
   ; check if MSB is set
   lda r3H ; to_H
   and #$80 ; keep only MSB
   cmp #$80
   bne _slice_to__check_pos
   ; else `from` is negative
   ; adding the u16 to the i16 should give the index
   clc
   lda r3L ; to_L
   adc r0L ; len_L
   sta r3L ; to_L
   lda r3H ; to_H
   adc r0H ; len_H
   sta r3H ; to_H

   ; check if MSB is set
   and #$80 ; keep only MSB
   cmp #$80
   bne _slice_to__to_ind_okay
   ; else MSB is set; this is an OOB index
   lda #1
   rts

_slice_to__check_pos:
   ;-----------------------------------------------------;
   ; Make sure that `to` < `len`                         ;
   ;-----------------------------------------------------;
   ; compare high bytes first
   lda r3H ; to_H
   cmp r0H ; len_H
   bcc _slice_to__to_ind_okay   ; `to` < `len`
   beq _slice_to__to_ind_byte2 ; high-byte is same.. check low-byte
   ; `to` >= `len`; set error
   lda #1
   rts

_slice_to__to_ind_byte2:
   ; now compare the low bytes
   lda r3L ; to_L
   cmp r0L ; len_L
   bcc _slice_to__to_ind_okay   ; `to` < `len`
   ; `to` >= `len`; set error
   lda #1
   rts

_slice_to__to_ind_okay:
   ;-----------------------------------------------------;
   ; Slice will not fail; continue.                      ;
   ;-----------------------------------------------------;
   ; update `len` to reflect resulting slice
   lda r3L ; to_L
   sta r0L ; len_L
   lda r3H ; to_H
   sta r0H ; len_H

   ; ptr_to_data will also be set from `src`.
   ldy #6
   lda (ZP_PTR_2),y
   sta r1L ; data_L
   iny
   lda (ZP_PTR_2),y
   sta r1H ; data_H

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

   ; slice completed successfully; set A = 0
   lda #0
   rts

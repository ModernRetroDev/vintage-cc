;[BUILTIN-BLOCK-START]
_ref__arr16_3b:
   ; get the memory address for a supplied array index
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO RETURN POINTER.                ;
   ; ZP_PTR_2 = POINTS TO ARRAY POINTER.                 ;
   ; ind (r0) = CONTAINS THE U16 INDEX POSITION.         ;
   ;-----------------------------------------------------;
   ; cap (r1) = Allocated capacity (u16)                 ;
   ;-----------------------------------------------------;

   ; set ZP_PTR_2 to point at array/slice header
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

   ; grab the allocated capacity.
   ldy #3
   lda (ZP_PTR_2),y
   sta r1L ; cap_L
   iny
   lda (ZP_PTR_2),y
   sta r1H ; cap_H

   ; check that `ind` < `cap`
   lda r0H ; ind
   cmp r1H ; cap
   bcc _ref__arr16_3b__okay   ; `ind` < `cap`
   beq _ref__arr16_3b__ck_byte2 ; high-byte is same.. check low-byte
   ; `ind` >= `cap`; set error
   lda #1
   rts

_ref__arr16_3b__ck_byte2:
   lda r0L ; ind
   cmp r1L ; cap
   bcc _ref__arr16_3b__okay   ; `ind` < `cap`
   ; `ind` >= `cap`; set error
   lda #1
   rts

_ref__arr16_3b__okay:
   ; increment ZP_PTR_2 by 6 bytes; ZP2 pts to data_start
   clc
   lda ZP_PTR_2
   adc #6
   sta ZP_PTR_3
   lda ZP_PTR_2+1
   adc #0
   sta ZP_PTR_3+1

   ; load the pointer to array/slice data
   ldy #0
   lda (ZP_PTR_3),y
   sta ZP_PTR_2
   iny
   lda (ZP_PTR_3),y
   sta ZP_PTR_2+1

   ; add the u16 index position
   clc
   lda ZP_PTR_2
   adc r0
   sta ZP_PTR_2
   lda ZP_PTR_2+1
   adc r0+1
   sta ZP_PTR_2+1

   ; now add the u16 index a second time
   clc
   lda ZP_PTR_2
   adc r0
   sta ZP_PTR_2
   lda ZP_PTR_2+1
   adc r0+1
   sta ZP_PTR_2+1

   ; now add the u16 index a final time; store to ZP_PTR_1
   ldy #0
   clc
   lda ZP_PTR_2
   adc r0
   sta (ZP_PTR_1),y
   iny
   lda ZP_PTR_2+1
   adc r0+1
   sta (ZP_PTR_1),y

   ; ref obtained with no errors; set A = 0
   lda #0
   rts

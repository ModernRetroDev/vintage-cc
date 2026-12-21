;REQUIRES  memory_copy
;
;[BUILTIN-BLOCK-START]
_clone__arr8_3b:
   ;-----------------------------------------------------;
   ; Copies length and data from SRC array to DEST array ;
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO DESTINATION ARRAY POINTER.     ;
   ; ZP_PTR_2 = POINTS TO SOURCE ARRAY POINTER.          ;
   ;-----------------------------------------------------;
   ; get the memory address for a supplied array index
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
   ;-----------------------------------------------------;
   ; Now the following are set:                          ;
   ; ZP_PTR_1 = POINTS TO START OF DEST. ARRAY.          ;
   ; ZP_PTR_2 = POINTS TO START OF SOURCE ARRAY.         ;
   ;-----------------------------------------------------;
   ; copy over the store array length from SRC to DEST
   ldy #1
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   iny
   lda #0
   sta (ZP_PTR_1),y

   ; store array allocation length to R2 (for MEM_COPY)
   ldy #3
   lda (ZP_PTR_2),y
   sta r2L
   lda #0
   sta r2H

   ; add the alloc length twice more since its 3Bytes per value
   clc
   lda r2L
   adc r2L
   sta r2L
   lda r2H
   adc #0
   sta r2H

   clc
   lda (ZP_PTR_2),y
   adc r2L
   sta r2L
   lda r2H
   adc #0
   sta r2H

   ; increment ZP_PTR_1 by 6 bytes; store to R1; now points to start of data
   clc
   lda ZP_PTR_1
   adc #6
   sta r1L
   lda ZP_PTR_1+1
   adc #0
   sta r1H

   ; increment ZP_PTR_2 by 6 bytes; store to R0; now points to start of data
   clc
   lda ZP_PTR_2
   adc #6
   sta r0L
   lda ZP_PTR_2+1
   adc #0
   sta r0H

   ; call the memory_copy routine
   jsr _memory_copy

   rts

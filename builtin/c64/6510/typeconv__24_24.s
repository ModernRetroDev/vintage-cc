;[BUILTIN-BLOCK-START]
_typeconv__24_24:
   ;-----------------------------------------------------;
   ; Convert a 24bit value type into a 24bit value.      ;
   ;-----------------------------------------------------;
   ; Clobbers A, Y                                       ;
   ;-----------------------------------------------------;
   ; from  (ZP_PTR_2) = Ptr to value to convert.         ;
   ; to    (ZP_PTR_1) = Place to store the value.        ;
   ;-----------------------------------------------------;
   ldy #0
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   iny
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   iny
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; check if MSB is set
   and #$80 ; keep only MSB
   cmp #$80 
   beq _typeconv__24_24__failed
   ; else: value converted without flipping the sign
   lda #0
   rts

_typeconv__24_24__failed:
   ; if MSB is set; a negative will turn positive or
   ; visa versa. Do the conversion anyhow; just notate
   ; what has happend.
   lda #1
   rts

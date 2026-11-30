;[BUILTIN-BLOCK-START]
_typeconv__24_8:
   ;-----------------------------------------------------;
   ; Convert a 24bit value type into an 8bit value.      ;
   ;-----------------------------------------------------;
   ; Clobbers A, Y                                       ;
   ;-----------------------------------------------------;
   ; from  (ZP_PTR_2) = Ptr to value to convert.         ;
   ; to    (ZP_PTR_1) = Place to store the value.        ;
   ;-----------------------------------------------------;
   ldy #0
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; check if MSB is set
   and #$80 ; keep only MSB
   cmp #$80 
   beq _typeconv__24_8__failed
   ; else: value converted without flipping the sign
   ; now... check if high bytes are non-zero
   iny
   lda (ZP_PTR_2),y
   cmp #0
   bne _typeconv__24_8__failed
   iny
   lda (ZP_PTR_2),y
   cmp #0
   bne _typeconv__24_8__failed
   ; else: no data loss in converting the value
   lda #0
   rts

_typeconv__24_8__failed:
   ; if MSB is set; a negative will turn positive or
   ; visa versa. Do the conversion anyhow; just notate
   ; what has happend.
   lda #1
   rts

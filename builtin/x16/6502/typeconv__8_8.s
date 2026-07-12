;[BUILTIN-BLOCK-START]
_typeconv__8_8:
   ;-----------------------------------------------------;
   ; Convert one 8bit value type into another.           ;
   ;-----------------------------------------------------;
   ; Clobbers A, Y                                       ;
   ;-----------------------------------------------------;
   ; from (A)        = Value to be converted.            ;
   ; to   (ZP_PTR_1) = Place to store the value.         ;
   ;-----------------------------------------------------;
   ldy #0
   sta (ZP_PTR_1),y
   ; check if MSB is set
   and #$80 ; keep only MSB
   cmp #$80 
   beq _typeconv__8_8__failed
   ; else: value converted without flipping the sign
   lda #0
   rts

_typeconv__8_8__failed:
   ; if MSB is set; a negative will turn positive or
   ; visa versa. Do the conversion anyhow; just notate
   ; what has happend.
   lda #1
   rts

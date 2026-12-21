;[BUILTIN-BLOCK-START]
_typeconv__8_24:
   ;-----------------------------------------------------;
   ; Converts an 8bit value type into a 24bit type.      ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, Y                                    ;
   ;-----------------------------------------------------;
   ; from (A)        = Value to be converted.            ;
   ; to   (ZP_PTR_1) = Place to store the value.         ;
   ;-----------------------------------------------------;
   ldy #0
   sta (ZP_PTR_1),y
   tax
   iny
   lda #0
   sta (ZP_PTR_1),y
   iny
   sta (ZP_PTR_1),y
   txa
   ; check if MSB is set
   and #$80 ; keep only MSB
   cmp #$80 
   beq _typeconv__8_24__failed
   ; else: value converted without flipping the sign
   lda #0
   rts

_typeconv__8_24__failed:
   ; if MSB is set; a negative will turn positive or
   ; visa versa. Do the conversion anyhow; just notate
   ; what has happend.
   lda #1
   rts

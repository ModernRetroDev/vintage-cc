;[BUILTIN-BLOCK-START]
_typeconv__16_24:
   ;-----------------------------------------------------;
   ; Convert a 16bit value type into a 24bit value.      ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, Y                                    ;
   ;-----------------------------------------------------;
   ; fromL (A)        = Low byte of value to convert.    ;
   ; fromH (X)        = High byte of value to convert.   ;
   ; to    (ZP_PTR_1) = Place to store the value.        ;
   ;-----------------------------------------------------;
   ldy #0
   sta (ZP_PTR_1),y
   iny
   txa
   sta (ZP_PTR_1),y
   iny
   lda #0
   sta (ZP_PTR_1),y
   txa
   ; check if MSB is set
   and #$80 ; keep only MSB
   cmp #$80 
   beq _typeconv__16_24__failed
   ; else: value converted without flipping the sign
   lda #0
   rts

_typeconv__16_24__failed:
   ; if MSB is set; a negative will turn positive or
   ; visa versa. Do the conversion anyhow; just notate
   ; what has happend.
   lda #1
   rts

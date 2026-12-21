;[BUILTIN-BLOCK-START]
_typeconv__16_8:
   ;-----------------------------------------------------;
   ; Convert a 16bit value type into an 8bit value.      ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, Y                                    ;
   ;-----------------------------------------------------;
   ; fromL (A)        = Low byte of value to convert.    ;
   ; fromH (X)        = High byte of value to convert.   ;
   ; to    (ZP_PTR_1) = Place to store the value.        ;
   ;-----------------------------------------------------;
   ldy #0
   sta (ZP_PTR_1),y
   ; check if MSB is set
   and #$80 ; keep only MSB
   cmp #$80 
   beq _typeconv__16_8__failed
   ; else: value converted without flipping the sign
   ; now... check if highbyte is non-zero
   txa
   cmp #0
   bne _typeconv__16_8__failed
   ; else: no data loss in converting the value
   lda #0
   rts

_typeconv__16_8__failed:
   ; if MSB is set; a negative will turn positive or
   ; visa versa. Do the conversion anyhow; just notate
   ; what has happend.
   lda #1
   rts

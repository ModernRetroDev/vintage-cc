;REQUIRES  putchar
;REQUIRES  print__u16
;
;[BUILTIN-BLOCK-START]
_print__i16:
   ;-----------------------------------------------------;
   ; X = LOW BYTE NUMBER TO BE PRINTED                   ;
   ; Y = HIGH BYTE NUMBER TO BE PRINTED                  ;
   ;-----------------------------------------------------;
   ; check if the MSB is set
   tya
   and #$80 ; and it against 0b10000000
   cmp #$80
   beq _print__i16__negative_value
   ; else its just a postive number
   jsr _print__u16
   rts

_print__i16__negative_value:
   ; print the negative sign
   lda #$2D
   jsr _putchar

   ; flip all bits and then add one
   txa
   eor #$FF
   clc
   adc #1
   tax
   tya
   eor #$FF
   adc #0
   tay
   jsr _print__u16
   rts
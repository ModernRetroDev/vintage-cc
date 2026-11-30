;REQUIRES  putchar
;REQUIRES  print__u8
;
;[BUILTIN-BLOCK-START]
_print__i8:
   ;-----------------------------------------------------;
   ; A = STARTS WITH NUMBER TO BE PRINTED                ;
   ;-----------------------------------------------------;
   tax ; store A value within X

   ; check if the MSB is set
   and #$80 ; and it against 0b10000000
   cmp #$80
   beq _print__i8__negative_value
   ; else its just a postive number; reset A
   txa
   jsr _print__u8
   rts

_print__i8__negative_value:
   ; print the negative sign
   lda #$2D
   jsr _putchar

   ; flip all bits and then add one
   txa
   eor #$FF
   clc
   adc #1
   jsr _print__u8
   rts

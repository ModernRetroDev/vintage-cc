;REQUIRES  putchar
;REQUIRES  print__u24
;
;[BUILTIN-BLOCK-START]
_print__i24:
   ;-----------------------------------------------------;
   ; X = LOW BYTE NUMBER TO BE PRINTED                   ;
   ; Y = MID BYTE NUMBER TO BE PRINTED                   ;
   ; A = HIGH BYTE NUMBER TO BE PRINTED                  ;
   ;-----------------------------------------------------;
   stx r0   ; val0_L
   sty r0+1 ; val0_M
   sta r0+2 ; val0_H

   ; check if the MSB is set
   and #$80 ; and it against 0b10000000
   cmp #$80
   beq _print__i24__negative_value
   ; else its just a postive number
   ldx r0   ; val0_L
   ldy r0+1 ; val0_M
   lda r0+2 ; val0_H
   jsr _print__u24
   rts

_print__i24__negative_value:
   ; print the negative sign
   lda #$2D
   jsr _putchar

   ; flip all bits and then add one
   lda r0   ; val0_L
   eor #$FF
   clc
   adc #1
   sta r0   ; val0_L
   lda r0+1 ; val0_M
   eor #$FF
   adc #0
   sta r0+1 ; val0_M
   lda r0+2 ; val0_H
   eor #$FF
   adc #0
   sta r0+2 ; val0_H

   ; now put things into the appropriate places
   ldx r0   ; val0_L
   ldy r0+1 ; val0_M
   lda r0+2 ; val0_H
   jsr _print__u24
   rts
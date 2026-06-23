;[BUILTIN-BLOCK-START]
_mul_by_10__u16:
   ;-----------------------------------------------------;
   ; A = LOW BYTE NUMBER TO BE MULTIPLIED BY 10          ;
   ; X = HIGH BYTE NUMBER TO BE MULTIPLIED BY 10         ;
   ;-----------------------------------------------------;
   ; Clobbers X, r0, r1, ZP_PTR_1                        ;
   ;-----------------------------------------------------;
   ; r0 = val_x8/res; working copy of V.                 ;
   ; r1 = val_x2; working copy of V.                     ;
   ;-----------------------------------------------------;
   ; r0 = val
   sta r0L ; val_L
   txa
   sta r0H ; val_H

   ; set ZP_PTR_1 to r0 (val)
   lda #<r0
   sta ZP_PTR_1
   lda #>r0
   sta ZP_PTR_1+1

   ; multiply value r0 by 2
   lda r0L
   asl
   sta r0L
   lda r0H
   rol
   sta r0H

   ; copy shifted value to r1
   lda r0L
   sta r1L ; val_x2_L
   lda r0H
   sta r1H ; val_x2_H

   ; multiply value in r0 by 4
   lda r0L
   asl
   sta r0L
   lda r0H
   rol
   sta r0H

   lda r0L
   asl
   sta r0L
   lda r0H
   rol
   sta r0H

   ; now add r1 to r0
   ; -- low byte
   clc
   lda r0L
   adc r1L
   sta r0L
   ; -- high byte
   lda r0H
   adc r1H
   sta r0H

   lda r0L
   ldx r0H

   ; `A` and `X`; now store the low and high bytes, respectively
   rts
;[BUILTIN-BLOCK-START]
_mul_by_10__u24:
   ;-----------------------------------------------------;
   ; r0-r0+2 = NUMBER TO BE MULTIPLIED BY 10             ;
   ;-----------------------------------------------------;
   ; Clobbers r0, r1, r2                                 ;
   ;-----------------------------------------------------;
   ; r0-r1L = val_x8/res; working copy of V.             ;
   ; r1H-r2 = val_x2; working copy of V.                 ;
   ;-----------------------------------------------------;

   ; multiply value r0 by 2
   lda r0
   asl
   sta r0
   lda r0+1
   rol
   sta r0+1
   lda r0+2
   rol
   sta r0+2

   ; copy shifted value to `val_x2`
   lda r0
   sta r1H ; val_x2_L
   lda r0+1
   sta r1H+1 ; val_x2_M
   lda r0+2
   sta r1H+2 ; val_x2_H

   ; multiply value in r0 by 4
   lda r0
   asl
   sta r0
   lda r0+1
   rol
   sta r0+1
   lda r0+2
   rol
   sta r0+2

   lda r0
   asl
   sta r0
   lda r0+1
   rol
   sta r0+1
   lda r0+2
   rol
   sta r0+2

   ; now add `val_x2` to `val_x8`
   ; -- low byte
   clc
   lda r0  ; val_x8_L
   adc r1H ; val_x2_L
   sta r0  ; res_L
   ; -- middle byte
   lda r0+1  ; val_x8_M
   adc r1H+1 ; val_x2_M
   sta r0+1  ; res_M
   ; -- high byte
   lda r0+2  ; val_x8_H
   adc r1H+2 ; val_x2_H
   sta r0+2  ; res_H

   ; result is now stored starting in `r0`
   rts
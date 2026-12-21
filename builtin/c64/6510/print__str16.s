;REQUIRES  print__char
;
;[BUILTIN-BLOCK-START]
_print__str16:
   ;-----------------------------------------------------;
   ; print out a string of characters                    ;
   ;-----------------------------------------------------;
   ; strptr (ZP_PTR_1) = Pointer to string/slice header. ;
   ;-----------------------------------------------------;
   ; work  (ZP_PTR_2) = Used for intermediate steps.     ;
   ; data  (ZP_PTR_3) = ptr_to_data.                     ;
   ;-----------------------------------------------------;
   ; ctr   (r0)       = Iteration counter.               ;
   ; len   (r1)       = Length of str16.                 ;
   ;-----------------------------------------------------;
   lda ZP_PTR_1
   sta ZP_PTR_2
   lda ZP_PTR_1+1
   sta ZP_PTR_2+1

   ; load the pointer to array/slice header; stored in ZP_PTR_1
   ldy #0
   lda (ZP_PTR_2),y
   sta ZP_PTR_1
   iny
   lda (ZP_PTR_2),y
   sta ZP_PTR_1+1

   ; increment ZP_PTR_1 by 6 bytes; ZP2 is addr of data_start_ptr
   clc
   lda ZP_PTR_1
   adc #6
   sta ZP_PTR_2
   lda ZP_PTR_1+1
   adc #0
   sta ZP_PTR_2+1

   ; load the pointer to array/slice data
   ldy #0
   lda (ZP_PTR_2),y
   sta ZP_PTR_3 ; `data_L`
   iny
   lda (ZP_PTR_2),y
   sta ZP_PTR_3+1 ; `data_H`

   ; zero out escape char indicator, X
   ldx #0
   ; point to the str16 length, Y
   ldy #1
   ; store str16 length to R1
   lda (ZP_PTR_1),y
   sta r1L ; `len_L`
   iny
   lda (ZP_PTR_1),y
   sta r1H ; `len_H`

   ; zero out iteration counter, R0
   lda #0
   sta r0L ; `ctr_L`
   sta r0H ; `ctr_H`

   ;-----------------------------------------------------;
   ; R0 = Now contains the counter.                      ;
   ; R1 = Now contains the str16 string length.          ;
   ; ZP_PTR_3 = Now points to string data.               ;
   ;-----------------------------------------------------;
   ldy #0
   jmp _print__str16__check_ctr
   ;
_print__str16__loop_start:
   iny
   lda r0L
   clc
   adc #1
   sta r0L
   ;
   lda r0H
   adc #0
   sta r0H

   ; see if Y has rolled over to zero
   cpy #0
   bne _print__str16__check_ctr
   ; ELSE; we have rolled over the y-ctr; increment ZP_PTR_3
   clc
   lda ZP_PTR_3+1
   adc #1
   sta ZP_PTR_3+1

_print__str16__check_ctr:
   ; compare low byte first
   lda r0L
   cmp r1L
   beq _print__str16__check_ctr_byte_2
   ; ELSE: low byte not equal; continue
   jmp _print__str16__print_char

_print__str16__check_ctr_byte_2:
   ; now compare high byte
   lda r0H
   cmp r1H
   beq _print__str16__done
   ; ELSE: high byte not equal; continue
   jmp _print__str16__print_char

_print__str16__print_char:
   cpx #1
   bne _print__str16__unescaped
   ;-----------------------------------------------------;
   ; Has preceding escape char                           ;
   ;-----------------------------------------------------;
   lda (ZP_PTR_3),y
   cmp #$6E ; `n` character
   bne _print__str16__check_backslash
   ; print an end of line character
   lda #$0D
   jsr CHROUT
   ldx #0
   jmp _print__str16__loop_start
_print__str16__check_backslash:
   lda (ZP_PTR_3),y
   cmp #$5C ; backslash char
   bne _print__str16__check_unhandled
   ; print out a backslash
   jsr CHROUT
   ldx #0
   jmp _print__str16__loop_start
_print__str16__check_unhandled:
   ldx #0
   jmp _print__str16__loop_start
_print__str16__unescaped:
   lda (ZP_PTR_3),y
   cmp #$5C ; backslash char
   bne _print__str16__unescaped_print
   ; else: set escape flag and continue
   ldx #1
   jmp _print__str16__loop_start
_print__str16__unescaped_print:
   jsr _print__char_flip_alpha
   jsr CHROUT
   jmp _print__str16__loop_start
_print__str16__done:
   lda #0 ; success
   rts

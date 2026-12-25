;[BUILTIN-BLOCK-START]
_refi__arr16:
   ;-----------------------------------------------------;
   ; Returns a pointer to an array element, resolving    ;
   ; a signed index: negative counts from the end.       ;
   ;-----------------------------------------------------;
   ; Clobbers A, Y, r0, r1, r2, ZP_PTR_3                 ;
   ;-----------------------------------------------------;
   ; dst   (ZP_PTR_1) = Points to return pointer.        ;
   ; src   (ZP_PTR_2) = Pointer to the array/slice.      ;
   ; ind   (r2L)      = Index (i8; r2H normalized).      ;
   ; is_i8 (r3L)      = Is the index an i8?.             ;
   ; nbyte (r4)       = # of bytes per element           ;
   ;-----------------------------------------------------;
   ; len   (r0)       = Length of array/slice (u16)      ;
   ; data  (r1)       = ptr_to_data from `src`.          ;
   ;-----------------------------------------------------;

   ; set ZP_PTR_2 to point at array/slice header
   lda ZP_PTR_2
   sta ZP_PTR_3
   lda ZP_PTR_2+1
   sta ZP_PTR_3+1

   ldy #0
   lda (ZP_PTR_3),y
   sta ZP_PTR_2
   iny
   lda (ZP_PTR_3),y
   sta ZP_PTR_2+1
   ; ZP_PTR_2 now points to the array/slice header

   ; grab the current length (u16)
   ldy #1
   lda (ZP_PTR_2),y
   sta r0L
   iny
   lda (ZP_PTR_2),y
   sta r0H

   ;-----------------------------------------------------;
   ; Normalize `ind`: for an i8 index the byte in r2L    ;
   ; is authoritative; sign-extend it into r2H so the    ;
   ; rest of the routine can work with a true 16-bit     ;
   ; value (callers may pass r2H zero- or                ;
   ; sign-extended).                                     ;
   ;-----------------------------------------------------;
   lda r3 ; is_i8
   cmp #1
   bne @sign_check_16

   lda r2L ; ind_L
   bmi @ext_is_neg
   lda #0
   jmp @ext_store
@ext_is_neg:
   lda #$FF
@ext_store:
   sta r2H
   jmp @sign_check_8

@sign_check_16:
   ; i16 index: r2 is already a signed 16-bit value
   lda r2H ; ind_H
   and #$80 ; keep only MSB
   cmp #$80
   bne @check_positive
   ; else `ind` is negative; handle below
   jmp @resolve_negative

@sign_check_8:
   ; i8 index: r2 is now a sign-extended 16-bit value
   lda r2H ; ind_H
   and #$80 ; keep only MSB
   cmp #$80
   bne @check_positive
   ; else `ind` is negative; handle below
   ; (fall through)

   ;-----------------------------------------------------;
   ; `ind` is negative: the resolved index is            ;
   ; `len + ind`. It is valid iff `len >= |ind|`.        ;
   ; (Comparing magnitudes is exact for every u16        ;
   ; length; testing the sign of the sum would           ;
   ; misfire once `len` exceeds 32767.)                  ;
   ;-----------------------------------------------------;
@resolve_negative:
   ; r2 = -ind  (two's complement; |ind| is positive)
   sec
   lda #0
   sbc r2L
   sta r2L
   lda #0
   sbc r2H
   sta r2H

   ; is `len` >= `|ind|`? compare high bytes first
   lda r0H ; len_H
   cmp r2H ; abs_H
   bcc @index_oob     ; len_H < abs_H; `len` < `|ind|`
   bne @resolve_ok    ; len_H > abs_H; `len` > `|ind|`
   ; high bytes are equal; compare low bytes
   lda r0L ; len_L
   cmp r2L ; abs_L
   bcs @resolve_ok    ; len_L >= abs_L
@index_oob:
   ; index out of bounds; set error
   lda #1
   rts

@resolve_ok:
   ; resolved index = len - |ind| (= len + ind)
   ; NOTE: SBC needs C=1 for "no borrow" — that is SEC, not CLC.
   sec
   lda r0L ; len_L
   sbc r2L ; abs_L
   sta r2L ; resolved_L
   lda r0H ; len_H
   sbc r2H ; abs_H
   sta r2H ; resolved_H

@checks_passed:
   ;-----------------------------------------------------;
   ; Indexing will not fail; continue.                   ;
   ;-----------------------------------------------------;
   ; set `data` to the start of array data.
   ldy #6
   lda (ZP_PTR_2),y
   sta r1L ; data_L
   iny
   lda (ZP_PTR_2),y
   sta r1H ; data_H

   ; set byte counter to zero
   ldx #0

   ; update `data` to include the offset from `ind`
@add_offset:
   clc
   lda r1L ; data_L
   adc r2L ; resolved_L
   sta r1L ; data_L
   lda r1H ; data_H
   adc r2H ; resolved_H
   sta r1H ; data_H

   ; check if it's the final byte
   inx
   cpx r4 ; nbyte
   bne @add_offset

   ; update the pointer.
   ldy #0
   lda r1L
   sta (ZP_PTR_1),y
   iny
   lda r1H
   sta (ZP_PTR_1),y

   ; indexing completed successfully; set A = 0
   lda #0
   rts

@check_positive:
   ;-----------------------------------------------------;
   ; Make sure that `ind` < `len`                        ;
   ;-----------------------------------------------------;
   ; compare high bytes first
   lda r2H ; ind_H
   cmp r0H ; len_H
   bcc @checks_passed   ; `ind` < `len`
   beq @check_positive_byte2 ; high-byte is same.. check low-byte
   ; `ind` >= `len`; set error
   lda #1
   rts

@check_positive_byte2:
   ; now compare the low bytes
   lda r2L ; ind_L
   cmp r0L ; len_L
   bcc @checks_passed   ; `ind` < `len`
   ; `ind` >= `len`; set error
   lda #1
   rts
;[BUILTIN-BLOCK-START]
_copy__arr8:
   ;-----------------------------------------------------;
   ; Copies length and data from SRC array to DEST array ;
   ; make sure that SRC data can fit into the DEST.      ;
   ;-----------------------------------------------------;
   ; dst @ ZP_PTR_1 = POINTS TO DEST. ARRAY POINTER.     ;
   ; src @ ZP_PTR_2 = POINTS TO SOURCE ARRAY POINTER.    ;
   ;-----------------------------------------------------;
   ; src.len @ r0: (u16) length of source                ;
   ; dst.cap @ r1: (u16) capacity of destination         ;
   ;-----------------------------------------------------;
   ; get the memory address for a supplied array index
   lda ZP_PTR_1
   sta ZP_PTR_3
   lda ZP_PTR_1+1
   sta ZP_PTR_3+1

   ldy #0
   lda (ZP_PTR_3),y
   sta ZP_PTR_1
   iny
   lda (ZP_PTR_3),y
   sta ZP_PTR_1+1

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
   ;-----------------------------------------------------;
   ; Now the following are set:                          ;
   ; ZP_PTR_1 = POINTS TO DEST. ARRAY HEADER.            ;
   ; ZP_PTR_2 = POINTS TO SOURCE ARRAY HEADER.           ;
   ;-----------------------------------------------------;
   ldy #1
   lda (ZP_PTR_2),y ; src
   sta r0L ; src.len_L
   iny
   lda (ZP_PTR_2),y ; src
   sta r0H ; src.len_H

   ldy #3
   lda (ZP_PTR_1),y ; dst
   sta r1L ; dst.cap_L
   iny
   lda (ZP_PTR_1),y ; dst
   sta r1H ; dst.cap_H

   ; check that SRC.LEN <= DEST.CAP
   lda r1H ; dst.cap_H
   cmp r0H ; src.len_H
   bcs @check_low; dst.cap_H >= src.len_H
@check_fail:
   lda #1
   rts

@check_low:
   lda r1L ; dst.cap_L
   cmp r0L ; src.len_L
   bcs @copy_ok; dst.cap_L >= src.len_L
   bra @check_fail

@copy_ok:
   ; store the array length within DEST
   ldy #1
   lda r0L ; src.len_L
   sta (ZP_PTR_1),y ; dst
   iny
   lda r0H ; src.len_H
   sta (ZP_PTR_1),y ; dst

   ; store the array length within R2 (for DMA COUNT)
   lda r0L ; src.len_L
   sta r2L
   lda r0H ; src.len_H
   sta r2H

   ; increment ZP_PTR_1 by 6 bytes
   clc
   lda ZP_PTR_1
   adc #6
   sta ZP_PTR_1
   lda ZP_PTR_1+1
   adc #0
   sta ZP_PTR_1+1

   ; load the pointer to array/slice data
   ldy #0
   lda (ZP_PTR_1),y
   sta r1L
   iny
   lda (ZP_PTR_1),y
   sta r1H
   ; store to R1; now points to start of data

   ; increment ZP_PTR_2 by 6 bytes; store to R0; now points to start of data
   clc
   lda ZP_PTR_2
   adc #6
   sta ZP_PTR_2
   lda ZP_PTR_2+1
   adc #0
   sta ZP_PTR_2+1

   ; load the pointer to array/slice data
   ldy #0
   lda (ZP_PTR_2),y
   sta r0L
   iny
   lda (ZP_PTR_2),y
   sta r0H

   ;-----------------------------------------------------;
   ; Linear CPU copy (replaces the X16 MEMORY_COPY       ;
   ; kernel call): r0 = src, r1 = dst, r2 = count        ;
   ;                                                      ;
   ; NOTE: an earlier port of this copy used the F256    ;
   ; 1D DMA engine, but it silently failed at runtime:   ;
   ; the DMA addresses memory with 19-bit SYSTEM BUS     ;
   ; addresses, and the identity bank assumption (bank   ;
   ; byte $00) does not hold for where the PGX loader    ;
   ; places this program. A plain CPU copy is bank-safe  ;
   ; and these copies are tiny (<= 110 bytes).           ;
   ;-----------------------------------------------------;
   lda r2L ; a zero-length copy is a no-op
   ora r2H
   beq @copy_done
   ldy #0
@copy_byte:
   lda (r0),y
   sta (r1),y
   iny
   bne @copy_count
   inc r0H ; crossed a page: bump both page bytes
   inc r1H
@copy_count:
   sec     ; decrement the 16-bit count held in r2
   lda r2L
   sbc #1
   sta r2L
   lda r2H
   sbc #0
   sta r2H
   bne @copy_byte
   lda r2L
   bne @copy_byte

@copy_done:
   lda #0 ; success!
   rts
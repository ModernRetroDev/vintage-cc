;REQUIRES  memory_copy
;
;[BUILTIN-BLOCK-START]
_concat__arr8:
   ;-----------------------------------------------------;
   ; Appends all data from SRC array to DEST array       ;
   ; make sure that SRC data can fit into the DEST.      ;
   ;-----------------------------------------------------;
   ; dst @ ZP_PTR_1 = POINTS TO DEST. ARRAY POINTER.     ;
   ; src @ ZP_PTR_2 = POINTS TO SOURCE ARRAY POINTER.    ;
   ;-----------------------------------------------------;
   ; src.len  @ r0: (u16) length of source               ;
   ; dst.cap  @ r1: (u16) capacity of destination        ;
   ; dst.len  @ r2: (u16) initial length of destination  ;
   ; dst.nlen @ r3: (u16) final length of destination    ;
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
   lda (ZP_PTR_1),y ; dst
   sta r2L ; dst.len_L
   iny
   lda (ZP_PTR_2),y ; src
   sta r0H ; src.len_H
   lda (ZP_PTR_1),y ; dst
   sta r2H ; dst.len_H

   ldy #3
   lda (ZP_PTR_1),y ; dst
   sta r1L ; dst.cap_L
   iny
   lda (ZP_PTR_1),y ; dst
   sta r1H ; dst.cap_H

   ; calculate final length
   clc
   lda r0L ; src.len_L
   adc r2L ; dst.len_L
   sta r3L ; dst.nlen_L
   lda r0H ; src.len_H
   adc r2H ; dst.len_H
   sta r3H ; dst.nlen_H

   ; check that DST.NLEN <= DEST.CAP
   lda r1H ; dst.cap_H
   cmp r3H ; dst.nlen_H
   bcs @check_low; dst.cap_H >= dst.nlen_H
@check_fail:
   lda #1
   rts

@check_low:
   lda r1L ; dst.cap_L
   cmp r3L ; dst.nlen_L
   bcs @copy_ok; dst.cap_L >= dst.nlen_L
   jmp @check_fail

@copy_ok:
   ; store the array length within DEST
   ldy #1
   lda r3L ; dst.nlen_L
   sta (ZP_PTR_1),y ; dst
   iny
   lda r3H ; dst.nlen_H
   sta (ZP_PTR_1),y ; dst

   ; preserve the initial length of DST in R3
   lda r2L ; dst.len_L
   sta r3L
   lda r2H ; dst.len_H
   sta r3H

   ; store the source length within R2 (for MEM_COPY)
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

   ; adjust R1 to reflect the initial length of DST
   ; (append point = data start + old dst.len)
   clc
   lda r1L
   adc r3L ; dst.len_L
   sta r1L
   lda r1H
   adc r3H ; dst.len_H
   sta r1H

   ; increment ZP_PTR_2 by 6 bytes; store to R0;
   ; now points to start of data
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

   ; call the memory_copy routine
   jsr _memory_copy
   lda #0 ; success!
   rts

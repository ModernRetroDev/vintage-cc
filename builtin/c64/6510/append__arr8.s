;REQUIRES  memory_copy
;
;[BUILTIN-BLOCK-START]
_append__arr8:
   ;-----------------------------------------------------;
   ; Append length and data from SRC array to DEST array ;
   ; make sure that SRC data can fit into the DEST.      ;
   ;-----------------------------------------------------;
   ; dst @ ZP_PTR_1 = POINTS TO DEST. ARRAY POINTER.     ;
   ; src @ ZP_PTR_2 = POINTS TO SOURCE ARRAY POINTER.    ;
   ;-----------------------------------------------------;
   ; src.len  @ r0: (u16) length of source               ;
   ; dst.cap  @ r1: (u16) capacity of destination        ;
   ; dst.len0 @ r4: (u16) initial length of destination  ;
   ; nlen     @ r3: (u16) new length of result           ;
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
   sta r4L ; dst.len0_L
   sta r3L ; nlen_L
   iny
   lda (ZP_PTR_2),y ; src
   sta r0H ; src.len_H
   lda (ZP_PTR_1),y ; dst
   sta r4H ; dst.len0_H
   sta r3H ; nlen_H

   ldy #3
   lda (ZP_PTR_1),y ; dst
   sta r1L ; dst.cap_L
   iny
   lda (ZP_PTR_1),y ; dst
   sta r1H ; dst.cap_H

   ; calculate new (combined) length
   clc
   lda r3L ; nlen_L
   adc r0L ; src.len_L
   sta r3L ; nlen_L
   ;
   lda r3H ; nlen_H
   adc r0H ; src.len_H
   sta r3H ; nlen_H

   ; check that nlen_H <= DEST.CAP
   lda r1H ; dst.cap_H
   cmp r3H ; nlen_H
   bcs @check_low; dst.cap_H >= nlen_H
@check_fail:
   lda #1
   rts

@check_low:
   lda r1L ; dst.cap_L
   cmp r3L ; nlen_L
   bcs @append_ok; dst.cap_L >= nlen_L
   jmp @check_fail

@append_ok:
   ; store the new length within DEST
   ldy #1
   lda r3L ; nlen_L
   sta (ZP_PTR_1),y ; dst
   iny
   lda r3H ; nlen_H
   sta (ZP_PTR_1),y ; dst

   ; store the src length within R2 (for MEM_COPY)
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

   ; increment r1 by dst.len to have the correct starting offset
   clc
   lda r1L ; offset_L
   adc r4L ; dst.len0_L
   sta r1L ; offset_L
   ;
   lda r1H ; offset_H
   adc r4H ; dst.len0_H
   sta r1H ; offset_H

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

   ; call the memory_copy routine
   jsr _memory_copy
   lda #0 ; success!
   rts

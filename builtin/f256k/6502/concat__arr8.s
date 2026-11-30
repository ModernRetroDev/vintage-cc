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
   bra @check_fail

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

   ; store the source length within R2 (for DMA COUNT)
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

   ;-----------------------------------------------------;
   ; F256 1D DMA copy (replaces the X16 MEMORY_COPY      ;
   ; kernel call): r0 = src, r1 = dst, r2 = count        ;
   ;                                                       ;
   ; NOTE: the DMA engine works with 19-bit SYSTEM BUS   ;
   ; addresses into the first 512KB of RAM, while the    ;
   ; array headers carry 16-bit pointers. The bank byte  ;
   ; is therefore written as $00: the arrays must live   ;
   ; in the first 64KB of system RAM (i.e. the MLUT maps ;
   ; CPU banks 0-7 identically to system banks 0-7).     ;
   ; The DMA registers at $DFxx require I/O bank 0 to be ;
   ; paged into CPU bank 6 (the default).                ;
   ;-----------------------------------------------------;
   lda r2L ; a zero-length copy is a no-op
   ora r2H
   beq @copy_done

   ; configure the engine for a linear copy
   lda #KERNEL_DMA_CTRL__ENABLE ; ENABLE set, FILL clear, 2D clear
   sta KERNEL_REG_DMA_CTRL

   ; source address: r0 -> DMA source address register
   lda r0L
   sta KERNEL_REG_DMA_SRC_ADDR
   lda r0H
   sta KERNEL_REG_DMA_SRC_ADDR+1
   stz KERNEL_REG_DMA_SRC_ADDR+2 ; bank byte (bits 16-18)

   ; destination address: r1 -> DMA destination address register
   lda r1L
   sta KERNEL_REG_DMA_DST_ADDR
   lda r1H
   sta KERNEL_REG_DMA_DST_ADDR+1
   stz KERNEL_REG_DMA_DST_ADDR+2 ; bank byte (bits 16-18)

   ; byte count: r2 -> DMA 1D copy count register
   lda r2L
   sta KERNEL_REG_DMA_1D_COPY_COUNT
   lda r2H
   sta KERNEL_REG_DMA_1D_COPY_COUNT+1
   stz KERNEL_REG_DMA_1D_COPY_COUNT+2 ; bank byte (bits 16-18)

   ; trigger the transfer and wait for it to complete
   lda KERNEL_REG_DMA_CTRL
   ora #KERNEL_DMA_CTRL__START
   sta KERNEL_REG_DMA_CTRL
@wait_dma:
   lda KERNEL_REG_DMA_STATUS
   and #KERNEL_DMA_STATUS__BUSY
   cmp #KERNEL_DMA_STATUS__BUSY
   beq @wait_dma

   stz KERNEL_REG_DMA_CTRL ; turn off the DMA engine

@copy_done:
   lda #0 ; success!
   rts

;[BUILTIN-BLOCK-START]
_clone__arr8_3b:
   ;-----------------------------------------------------;
   ; Copies length and data from SRC array to DEST array ;
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO DESTINATION ARRAY POINTER.     ;
   ; ZP_PTR_2 = POINTS TO SOURCE ARRAY POINTER.          ;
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
   ; ZP_PTR_1 = POINTS TO START OF DEST. ARRAY.          ;
   ; ZP_PTR_2 = POINTS TO START OF SOURCE ARRAY.         ;
   ;-----------------------------------------------------;
   ; copy over the store array length from SRC to DEST
   ldy #1
   lda (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   iny
   lda #0
   sta (ZP_PTR_1),y

   ; store array allocation length to R2 (for DMA COUNT)
   ldy #3
   lda (ZP_PTR_2),y
   sta r2L
   lda #0
   sta r2H

   ; add the alloc length twice more since its 3Bytes per value
   clc
   lda r2L
   adc r2L
   sta r2L
   lda r2H
   adc #0
   sta r2H

   clc
   lda (ZP_PTR_2),y
   adc r2L
   sta r2L
   lda r2H
   adc #0
   sta r2H

   ; increment ZP_PTR_1 by 6 bytes; store to R1; now points to start of data
   clc
   lda ZP_PTR_1
   adc #6
   sta r1L
   lda ZP_PTR_1+1
   adc #0
   sta r1H

   ; increment ZP_PTR_2 by 6 bytes; store to R0; now points to start of data
   clc
   lda ZP_PTR_2
   adc #6
   sta r0L
   lda ZP_PTR_2+1
   adc #0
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
   rts

;REQUIRES  readchar
;[BUILTIN-BLOCK-START]
_read:
   ;-----------------------------------------------------;
   ; Reads in (up to N-bytes) of data and stores it in   ;
   ; the DEST array; also sets it's length. It must      ;
   ; check that N-bytes can fit into the DEST.           ;
   ;-----------------------------------------------------;
   ; dst @ ZP_PTR_1 = POINTS TO DEST. ARRAY POINTER.     ;
   ; n_bytes @ r0: (u16) max number of bytes to read     ;
   ;-----------------------------------------------------;
   ; dst_hdr @ ZP_PTR_2 = POINTS TO DEST. ARRAY HEADER.  ;
   ;-----------------------------------------------------;
   ; dst.cap @ r1: (u16) capacity of destination         ;
   ; n_read  @ r2: (u16) number of bytes read            ;
   ;-----------------------------------------------------;
   ; Returns A = 0 on success; A = 1 if N-BYTES does     ;
   ; not fit within DEST.CAP. Reading stops early when   ;
   ; the input device signals EOT; N_READ then holds the ;
   ; actual number of bytes stored.                      ;
   ;-----------------------------------------------------;
   ; CLOBBERS: r0 (becomes bytes-remaining), r3,         ;
   ;           ZP_PTR_1..ZP_PTR_3                        ;
   ;-----------------------------------------------------;
   ; get the memory address for a supplied array index
   lda ZP_PTR_1
   sta ZP_PTR_3
   lda ZP_PTR_1+1
   sta ZP_PTR_3+1

   ldy #0
   lda (ZP_PTR_3),y
   sta ZP_PTR_1
   sta ZP_PTR_2
   iny
   lda (ZP_PTR_3),y
   sta ZP_PTR_1+1
   sta ZP_PTR_2+1

   ;-----------------------------------------------------;
   ; Now the following are set:                          ;
   ; ZP_PTR_1 = POINTS TO DEST. ARRAY HEADER.            ;
   ; ZP_PTR_2 = POINTS TO DEST. ARRAY HEADER.            ;
   ;-----------------------------------------------------;
   ldy #3
   lda (ZP_PTR_1),y ; dst
   sta r1L ; dst.cap_L
   iny
   lda (ZP_PTR_1),y ; dst
   sta r1H ; dst.cap_H

   ; check that n_bytes <= DEST.CAP
   lda r1H ; dst.cap_H
   cmp r0H ; n_bytes_H
   bcc @check_fail ; dst.cap_H < n_bytes_H
   bne @store_ok   ; dst.cap_H > n_bytes_H; low bytes moot
   lda r1L ; dst.cap_L
   cmp r0L ; n_bytes_L
   bcc @check_fail ; dst.cap_L < n_bytes_L

@store_ok:
   ; set `n_read` to zero
   lda #0
   sta r2H ; n_read_H
   sta r2L ; n_read_L

   ; increment ZP_PTR_1 by 6 bytes; ZP_PTR_2 now points
   ; at the ptr_to_data field of the DEST header
   clc
   lda ZP_PTR_1
   adc #6
   sta ZP_PTR_2
   lda ZP_PTR_1+1
   adc #0
   sta ZP_PTR_2+1

   ; load the pointer to array/slice data; store to R3;
   ; R3 now points to the current write position
   ldy #0
   lda (ZP_PTR_2),y
   sta r3L
   iny
   lda (ZP_PTR_2),y
   sta r3H

@read_loop:
   ; stop once all N-BYTES (r0) have been consumed
   lda r0L
   ora r0H
   beq @read_done

   ; read the next byte from the default input device
   ; (X = byte, A = EOT status — see `readchar`)
   jsr _readchar
   sta ZP_PTR_3 ; stash EOT status while the byte is kept
   txa
   ; A - now contains the byte read

   ; store the byte at the current write position
   ldy #0
   sta (r3),y

   ; advance the write pointer (r3 += 1)
   inc r3L
   bne @adv_read_ptr
   inc r3H
@adv_read_ptr:
   ; increment `n_read` (r2 += 1)
   inc r2L
   bne @adv_n_read
   inc r2H
@adv_n_read:
   ; decrement bytes remaining (r0 -= 1)
   sec
   lda r0L
   sbc #1
   sta r0L
   lda r0H
   sbc #0
   sta r0H

   ; if EOT was set on this byte, the input is exhausted
   lda ZP_PTR_3
   bne @read_done
   bra @read_loop

@read_done:
   ; store the array length within DEST
   ldy #1
   lda r2L ; n_read_L
   sta (ZP_PTR_1),y ; dst.length_L
   iny
   lda r2H ; n_read_H
   sta (ZP_PTR_1),y ; dst.length_H

   lda #0 ; success!
   rts

@check_fail:
   ; no bytes were read; keep N_READ well-defined
   lda #0
   sta r2H ; n_read_H
   sta r2L ; n_read_L
   lda #1 ; error: N-BYTES does not fit within DEST.CAP
   rts

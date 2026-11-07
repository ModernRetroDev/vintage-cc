;[BUILTIN-BLOCK-START]
_readln:
   ;-----------------------------------------------------;
   ; Reads bytes from the default input device and       ;
   ; stores them in the DEST array until a LF ($0A) is   ;
   ; found; the LF is consumed but NOT stored. It also   ;
   ; sets DEST's length.                                 ;
   ;-----------------------------------------------------;
   ; dst @ ZP_PTR_1 = POINTS TO DEST. ARRAY POINTER.     ;
   ;-----------------------------------------------------;
   ; dst_hdr @ ZP_PTR_2 = POINTS TO DEST. ARRAY HEADER.  ;
   ;-----------------------------------------------------;
   ; rem     @ r0: (u16) capacity remaining              ;
   ; n_read  @ r2: (u16) number of bytes read            ;
   ;-----------------------------------------------------;
   ; Returns A = 0 on success; A = 1 if a LF was not     ;
   ; found before DEST.CAP was exhausted (the line does  ;
   ; not fit). On error DEST's length is still updated   ;
   ; to the number of bytes stored before the overflow   ;
   ; (the line is truncated at capacity) and N_READ      ;
   ; holds that same count. A line of exactly DEST.CAP   ;
   ; bytes followed by a LF fits and succeeds. Reading   ;
   ; stops early when the input device signals EOT; the  ;
   ; unterminated partial line is stored and A = 0 is    ;
   ; returned with N_READ holding its actual length.     ;
   ;-----------------------------------------------------;
   ; CLOBBERS: r0, r2, r3, ZP_PTR_1..ZP_PTR_3            ;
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
   ; seed the remaining-capacity counter: r0 = DEST.CAP
   ldy #3
   lda (ZP_PTR_1),y ; dst
   sta r0L ; rem_L
   iny
   lda (ZP_PTR_1),y ; dst
   sta r0H ; rem_H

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
   ; read the next byte from the default input device
   jsr CHRIN
   tax
   jsr READST
   and #$40 ; EOT status; set ON the last byte read
   sta ZP_PTR_3 ; stash EOT status while the byte is kept
   txa
   ; A - now contains the byte read

   ; a CR terminates the line; it is consumed, not stored
   cmp #$0D
   beq @read_done

   ; stop with an error once all capacity (r0) is spent
   ; and no LF has been found
   lda r0L
   ora r0H
   beq @check_fail ; DEST.CAP exhausted before a LF

   ; reload the byte read (the capacity check clobbered A)
   txa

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
   ; decrement capacity remaining (r0 -= 1)
   sec
   lda r0L
   sbc #1
   sta r0L
   lda r0H
   sbc #0
   sta r0H

   ; if EOT was set on this byte, the input is exhausted
   ; before a LF arrived; keep the partial line
   lda ZP_PTR_3
   bne @read_done
   bra @read_loop

@read_done:
   lda #0 ; success!
   bra @store_len

@check_fail:
   ; no LF was found before DEST.CAP was exhausted;
   ; N_READ holds the bytes stored before the overflow
   lda #1 ; error: no LF within DEST.CAP

@store_len:
   pha ; stash the return code
   ; store the array length within DEST
   ldy #1
   lda r2L ; n_read_L
   sta (ZP_PTR_1),y ; dst.length_L
   iny
   lda r2H ; n_read_H
   sta (ZP_PTR_1),y ; dst.length_H
   pla
   rts

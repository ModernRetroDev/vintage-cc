;[BUILTIN-BLOCK-START]
_memory_copy:
   ;-----------------------------------------------------;
   ; C64 replacement for the X16-only KERNAL MEMORY_COPY ;
   ;-----------------------------------------------------;
   ; r0 = source address.                                ;
   ; r1 = dest address.                                  ;
   ; r2 = count (forward copy; regions can't overlap).   ;
   ;-----------------------------------------------------;
   ldy #0
@copy_loop:
   lda r2L
   ora r2H
   beq @copy_done
   lda (r0),y
   sta (r1),y
   inc r0L
   bne @copy_s1
   inc r0H
@copy_s1:
   inc r1L
   bne @copy_s2
   inc r1H
@copy_s2:
   lda r2L
   bne @copy_s3
   dec r2H
@copy_s3:
   dec r2L
   jmp @copy_loop
@copy_done:
   rts

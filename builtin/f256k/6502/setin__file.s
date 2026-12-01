;[BUILTIN-BLOCK-START]
_setin__file:
   ; change the default input to a file read
   ;-------------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO FILE PTR TO BE SET AS DEFAULT.   ;
   ;-------------------------------------------------------;
   ; X16 equivalent: CHKIN. The F256 kernel has no        ;
   ; default-input device, so the stream number is        ;
   ; recorded in VINTAGE_IN_STREAM and the input target   ;
   ; in VINTAGE_IO_TARGET (the same variable the write    ;
   ; side uses; the compiler's `setin__default` emits it).;
   ;-------------------------------------------------------;
   ; NOTE: unlike the X16 original, the `is_open` flag   ;
   ; is not checked — the F256 `open__file` builtin does  ;
   ; not maintain it. The mode check still rejects files  ;
   ; that were not configured for reading.               ;
   ;-------------------------------------------------------;
   lda ZP_PTR_1
   sta ZP_PTR_2
   lda ZP_PTR_1+1
   sta ZP_PTR_2+1

   ldy #0
   lda (ZP_PTR_2),y
   sta ZP_PTR_1
   iny
   lda (ZP_PTR_2),y
   sta ZP_PTR_1+1
   ; ZP_PTR_1 now points to `FILE` header

   ; make sure `FILE` was opened in read mode
   ldy #0
   lda (ZP_PTR_1),y
   cmp #0
   bne @error

   ; load stream number
   ldy #2
   lda (ZP_PTR_1),y
   ; when the input stream changes, drop any byte
   ; `readchar` had peeked ahead from the old stream.
   ; (A close + reopen that reuses the same stream
   ; number is covered by the `open__file` patch.)
   cmp VINTAGE_IN_STREAM
   beq @adopt_stream
   stz VINTAGE_IN_PENDING
@adopt_stream:
   sta VINTAGE_IN_STREAM

   ; set the Vintage IO target to FILE
   lda #VINTAGE_IO_TARGET__FILE
   sta VINTAGE_IO_TARGET

   lda #0 ; error = FALSE
   rts

@error:
   lda #1 ; error = TRUE
   rts

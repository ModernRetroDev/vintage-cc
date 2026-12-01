;[BUILTIN-BLOCK-START]
_readchar:
   ;-----------------------------------------------------;
   ; Read a char from STDIN.                             ;
   ;-----------------------------------------------------;
   ; X16 equivalent: CHRIN + READST. The F256 kernel has ;
   ; no default-input device; the "current input" is the ;
   ; stream recorded by `setin__file` in                 ;
   ; VINTAGE_IO_TARGET / VINTAGE_IN_STREAM (the write     ;
   ; side keeps its own stream in VINTAGE_IO_STREAM).    ;
   ;-----------------------------------------------------;
   ; X = character read; A = EOT status ($40 when the    ;
   ; byte returned is the LAST byte of the input, 0      ;
   ; otherwise) — matching the X16 CHRIN/READST          ;
   ; contract exactly.                                   ;
   ;-----------------------------------------------------;
   ; To know that a byte is the last one, one byte is    ;
   ; always peeked ahead into VINTAGE_IN_PENDING(_BYTE). ;
   ; `setin__file` and `open__file` invalidate the       ;
   ; pending byte whenever the input stream changes.     ;
   ;-----------------------------------------------------;
   ; CLOBBERS: X, A                                      ;
   ;-----------------------------------------------------;
   lda VINTAGE_IO_TARGET
   cmp #VINTAGE_IO_TARGET__FILE
   bne @stdin

@file:
   lda VINTAGE_IN_PENDING
   bne @deliver
   ; fill the pending buffer with the first byte
   jsr readchar__fetch
   cmp #$40
   beq @no_data
@deliver:
   ; hand back the pending byte; the fetch that peeks
   ; one byte ahead yields this byte's EOT status
   lda VINTAGE_IN_PENDING_BYTE
   tax
   ; X - now contains the character read
   stz VINTAGE_IN_PENDING
   jsr readchar__fetch
   ; A - now contains EOT status
   rts

@no_data:
   ; the stream was already exhausted
   ldx #0
   lda #$40
   rts

@stdin:
   ; wait for the next key-press event from the kernel
@stdin_wait:
   jsr KERNEL_FN_NEXT_EVENT
   ; keep looping until we get an event
   bcs @stdin_wait

   lda VINTAGE_NEXT_EVENT
   cmp #KERNEL_EVENT_KEY__PRESSED
   beq @stdin_got
   bra @stdin_wait
@stdin_got:
   ; NextEvent copies 7 event bytes to VINTAGE_NEXT_EVENT:
   ; +3 keyboard, +4 raw, +5 ascii, +6 flags
   ldx VINTAGE_NEXT_EVENT+5
   lda #0 ; EOT status: never on a key press
   rts


readchar__fetch:
   ;-----------------------------------------------------;
   ; Fetch one byte from the current input stream into   ;
   ; the pending buffer (VINTAGE_IN_PENDING_BYTE).       ;
   ; Returns A = 0 when a byte was stored; A = $40 when  ;
   ; the stream is exhausted (EOF or error).             ;
   ;-----------------------------------------------------;
   lda VINTAGE_IN_STREAM
   sta KERNEL_ARGS_FILE_READ_STREAM
   lda #1
   sta KERNEL_ARGS_FILE_READ_BUFLEN
   jsr KERNEL_FN_FILE_READ
   bcs @exhausted ; the kernel could not queue the request

@wait:
   jsr KERNEL_FN_NEXT_EVENT
   ; keep looping until we get an event
   bcs @wait

   lda VINTAGE_NEXT_EVENT
   ;
   cmp #KERNEL_EVENT_FILE__DATA
   beq @data
   ;
   cmp #KERNEL_EVENT_FILE__EOF
   beq @exhausted
   ;
   cmp #KERNEL_EVENT_FILE__ERROR
   beq @exhausted
   ; some unrelated event; keep waiting for the read
   bra @wait
   ;
@exhausted:
   lda #$40
   rts
   ;
@data:
   ; copy the single byte out of the event's data page
   lda #<VINTAGE_IN_PENDING_BYTE
   sta KERNEL_ARGS_READ_DATA_BUF
   lda #>VINTAGE_IN_PENDING_BYTE
   sta KERNEL_ARGS_READ_DATA_BUF+1
   lda #1
   sta KERNEL_ARGS_READ_DATA_BUFLEN
   jsr KERNEL_FN_READ_DATA
   ;
   lda #1
   sta VINTAGE_IN_PENDING
   lda #0 ; success!
   rts

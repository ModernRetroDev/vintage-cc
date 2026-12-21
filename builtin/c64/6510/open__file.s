;[BUILTIN-BLOCK-START]
_open__file:
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO FILE PTR TO BE OPENED.         ;
   ;-----------------------------------------------------;
   ; CLOBBERS ZP_PTR_2, ZP_PTR_3, and ZP_PTR_4.          ;
   ;-----------------------------------------------------;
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

   ; make sure `FILE` was not open before opening
   ldy #6
   lda (ZP_PTR_1),y
   cmp #0
   bne _open__file__err

   ; set ZP_PTR_2 to point to the header for the str8 filename
   ldy #04
   lda (ZP_PTR_1),y
   sta ZP_PTR_2
   iny
   lda (ZP_PTR_1),y
   sta ZP_PTR_2+1

   ; ZP_PTR_2 now points to the str8 filename header

   ; save a copy of the str8 pointer in ZP_PTR_3
   clc
   lda ZP_PTR_2
   adc #06 ; skip over: str_type (1), length (2), allocated (2), and elemsize (1)
   sta ZP_PTR_3
   lda ZP_PTR_2+1
   adc #0
   sta ZP_PTR_3+1
   ; ZP_PTR_3; now stores the pointer to data start

   ldy #0
   lda (ZP_PTR_3),y
   sta ZP_PTR_4
   iny
   lda (ZP_PTR_3),y
   sta ZP_PTR_4+1
   ; ZP_PTR_4

   ; load str8 length from ZP_PTR_2
   ldy #1
   lda (ZP_PTR_2),y

   ; adjust ZP_PTR_4 to point at str8 data
   ldx ZP_PTR_4
   ldy ZP_PTR_4+1
   
   ;-----------------------------------------------------;
   ; Set the name of the file to be opened               ;
   ;-----------------------------------------------------;
   jsr SETNAM

   ; store the device# within ZP_PTR_2
   ldy #01
   lda (ZP_PTR_1),y
   sta ZP_PTR_2

   ; store the mode within ZP_PTR_2+1
   ldy #0
   lda (ZP_PTR_1),y
   sta ZP_PTR_2+1

   ; load channel number into A
   ldy #2
   lda (ZP_PTR_1),y   ; A = LFN (channel)
   pha
   clc
   adc #1   ; SA = LFN+1: a unique general channel per file
   tay

   ldx ZP_PTR_2  ; device #
   pla           ; A = LFN
 
   ;-----------------------------------------------------;
   ; Set other file parameters                           ;
   ;-----------------------------------------------------;
   jsr SETLFS
   
   ;-----------------------------------------------------;
   ; Open the File                                       ;
   ;-----------------------------------------------------;
   jsr OPEN

   ;-----------------------------------------------------;
   ; Check for an error in opening the file              ;
   ;-----------------------------------------------------;
   bcs _open__file__err ; carry flag set (in the event of an error)
   ; else; no error
   ; set file `is_open` to `true`
   ldy #6
   lda #1
   sta (ZP_PTR_1),y
   ; return no-error
   lda #0
   rts

_open__file__err:
   lda #1
   rts

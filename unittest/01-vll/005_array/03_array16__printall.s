;--------------------------------------------------------;
; PLATFORM BOILERPLATE                                   ;
;--------------------------------------------------------;
.include "x16.inc"

.org $080D
.segment "STARTUP"
.segment "INIT"
.segment "ONCE"
.segment "CODE"

   jmp fn_main

;--------------------------------------------------------;
; VARIABLE DEFINITIONS                                   ;
;--------------------------------------------------------;
var__main__f: ; type: file
   .byte <(var__main__f+2), >(var__main__f+2) ; ptr_addr (u16)
   .byte $00 ; mode (u8)
   .byte $08 ; device (u8)
   .byte $00 ; channel (u8)
   .byte $00 ; status (u8)
   .byte $00, $00 ; fname (u16)
   .byte $00 ; is_open (bool)

var__main__nxt: ; type: u8
   .byte $00

var__main__cmpres: ; type: u8
   .byte $00

var__main__ctr: ; type: u16
   .byte $00, $00

var__main__ptr: ; type: ptr
   .byte $00, $00

var__main__stop: ; type: u16
   .byte $00, $00

var__main___error: ; type: bool
   .byte $00

str8_0x0000: ; type: str8
   .byte <(str8_0x0000+2), >(str8_0x0000+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $1C, $00 ; length (u16)
   .byte $1C, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0000+10), >(str8_0x0000+10) ; ptr_to_data (u16)
   ; data start
   .byte $40,$3A,$30,$33,$5F,$61,$72,$72,$61,$79
   .byte $31,$36,$5F,$5F,$70,$72,$69,$6E,$74,$61
   .byte $6C,$6C,$2E,$75,$74,$65,$73,$74
   .byte $00 ; null terminator (u8)

str8_0x0001: ; type: str8
   .byte <(str8_0x0001+2), >(str8_0x0001+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2A, $00 ; length (u16)
   .byte $2A, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0001+10), >(str8_0x0001+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$23
   .byte $00 ; null terminator (u8)

str8_0x0002: ; type: str8
   .byte <(str8_0x0002+2), >(str8_0x0002+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2A, $00 ; length (u16)
   .byte $2A, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0002+10), >(str8_0x0002+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$20,$70,$72,$69,$6E,$74,$20,$61,$6C
   .byte $6C,$20,$76,$61,$6C,$75,$65,$73,$20,$66
   .byte $72,$6F,$6D,$20,$77,$69,$74,$68,$69,$6E
   .byte $20,$74,$68,$65,$20,$61,$72,$72,$61,$79
   .byte $20,$23
   .byte $00 ; null terminator (u8)

str8_0x0003: ; type: str8
   .byte <(str8_0x0003+2), >(str8_0x0003+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $02, $00 ; length (u16)
   .byte $02, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0003+10), >(str8_0x0003+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$20
   .byte $00 ; null terminator (u8)

arr16__main__array: ; type: arr16__u8
   .byte <(arr16__main__array+2), >(arr16__main__array+2) ; ptr_addr (u16)
   .byte $02 ; array_type (u16)
   .byte $00,$00 ; length (u16)
   .byte $00,$02 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(arr16__main__array+10), >(arr16__main__array+10) ; ptr_to_data (u16)
   ; data start
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00,$00,$00,$00,$00,$00,$00,$00,$00
   .byte $00,$00

;--------------------------------------------------------;
; BUILT-IN FUNCTIONS                                     ;
;--------------------------------------------------------;
.global _close__file
.global _div_by_10__u8
.global _eval_eq__u16
.global _mul_by_10__u8
.global _open__file
.global _print__endl
.global _print__str8
.global _print__u16_x
.global _print__u8
.global _print__u8_x
.global _ref__arr16
.global _setout__file
.global _setup__file
.global _shutdown


_close__file:
   ; close an open file
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO A FILE PTR TO BE CLOSED.       ;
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

   ; make sure `FILE` was open before allowing it to close
   ldy #6
   lda (ZP_PTR_1),y
   cmp #1
   bne _close__file__error
   ; else: file was open; set as closed
   ; set file `is_open` to `FALSE`
   lda #0
   sta (ZP_PTR_1),y

   ldy #4
   lda #1
   sta (ZP_PTR_1),y

   ; load channel number into A
   ldy #2
   lda (ZP_PTR_1),y
   jsr CLOSE

   lda #0 ; error = FALSE
   rts

_close__file__error:
   lda #1 ; error = TRUE
   rts


_div_by_10__u8:
   ;-----------------------------------------------------;
   ; A = STARTS WITH NUMBER TO BE DIVIDED BY 10          ;
   ;-----------------------------------------------------;
   ; Clobbers X, Y, r0, r1                               ;
   ;-----------------------------------------------------;
   ; X  = working copy of A.                             ;
   ; Y  = loop iteration counter.                        ;
   ; r0 = 10's multiple.                                 ;
   ; r1 = result of A/10.                                ;
   ;-----------------------------------------------------;
   tax    ; X = backup A to X
   ldy #0 ; Y = iteration ctr
   lda #0
   sta r1 ; r1 = result; starts as a zero

   lda #160 ; load 10 << 4; store in r0
   sta r0

_div_by_10__u8__loop__check:
   ; check if iteration ctr is zero
   tya
   cmp #5
   bne _div_by_10__u8__loop
   ; else: the loop is now over
   lda r1 ; r1 has the result
   rts

_div_by_10__u8__loop:
   ; shift result value
   asl r1

   txa
   cmp r0
   ; check if value >= r0
   bcs _div_by_10__u8__loop__gteq
   bra _div_by_10__u8__loop__shift_inc

_div_by_10__u8__loop__gteq:
   ; subtract 10's multiple from remainder
   txa
   sec
   sbc r0
   tax
   ; add to the result
   lda r1
   ora #%00000001
   sta r1

_div_by_10__u8__loop__shift_inc:
   ; shift 10 value down
   lda r0
   clc
   ror
   sta r0
   ;
   iny
   bra _div_by_10__u8__loop__check


_eval_eq__u16:
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO VALUE ONE.                     ;
   ; ZP_PTR_2 = POINTS TO VALUE TWO.                     ;
   ;-----------------------------------------------------;
   ; compare low byte first
   ldy #0
   lda (ZP_PTR_2),y
   cmp (ZP_PTR_1),y
   beq _eval_eq__u16__byte_2
   ; low byte not equal; exit now
   lda #0
   bra _eval_eq__u16__out

_eval_eq__u16__byte_2:
   ; now compare high byte
   ldy #1
   lda (ZP_PTR_2),y
   cmp (ZP_PTR_1),y
   beq _eval_eq__u16__true
   ; high byte not equal; exit now
   lda #0
   bra _eval_eq__u16__out
_eval_eq__u16__true:
   lda #1
_eval_eq__u16__out:
   rts


_mul_by_10__u8:
   ;-----------------------------------------------------;
   ; A = STARTS WITH NUMBER TO BE MULTIPLIED BY 10       ;
   ;-----------------------------------------------------;
   tax ; save a copy of A within X
   asl ; shift A left by one bit
   tay ; save a copy of A within Y
   asl ; shift A left by one bit
   asl ; shift A left by one bit
   sta ZP_PTR_2 ; store A value to ZERO PAGE
   tya ; copy Y back into A

   clc ; clear carry
   adc ZP_PTR_2
   ; A now contains the result ;
   rts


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
   lda (ZP_PTR_1),y

   ldx ZP_PTR_2   ; device #
   ldy ZP_PTR_2+1 ; mode
   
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


_print__endl:
   ; print an end of line character
   lda #$0D
   jsr CHROUT
   rts


_print__str8:
   ;-----------------------------------------------------;
   ; print out a string of characters                    ;
   ;-----------------------------------------------------;
   ; strptr (ZP_PTR_1) = Pointer to string/slice header. ;
   ;-----------------------------------------------------;
   ; work  (ZP_PTR_2) = Used for intermediate steps.     ;
   ; data  (ZP_PTR_3) = ptr_to_data.                     ;
   ;-----------------------------------------------------;
   ; len   (r0)       = Length of str8.                  ;
   ;-----------------------------------------------------;
   lda ZP_PTR_1
   sta ZP_PTR_2
   lda ZP_PTR_1+1
   sta ZP_PTR_2+1

   ; load the pointer to array/slice header; stored in ZP_PTR_1
   ldy #0
   lda (ZP_PTR_2),y
   sta ZP_PTR_1
   iny
   lda (ZP_PTR_2),y
   sta ZP_PTR_1+1

   ; increment ZP_PTR_1 by 6 bytes; ZP2 is addr of data_start_ptr
   clc
   lda ZP_PTR_1
   adc #6
   sta ZP_PTR_2
   lda ZP_PTR_1+1
   adc #0
   sta ZP_PTR_2+1

   ; load the pointer to array/slice data
   ldy #0
   lda (ZP_PTR_2),y
   sta ZP_PTR_3
   iny
   lda (ZP_PTR_2),y
   sta ZP_PTR_3+1

   ; zero out escape char indicator, X
   ldx #0
   ; point to the str8 length, Y
   ldy #1
   ; store str8 length to ZP_PTR_2
   lda (ZP_PTR_1),y
   sta r0 ; `len`
   ; zero out iteration counter, Y
   ldy #0

print__str8_loop:
   cpy r0 ; `len`
   beq print__str8_done
   cpx #1
   bne print__str8_unescaped
   ;-----------------------------------------------------;
   ; Has preceding escape char                           ;
   ;-----------------------------------------------------;
   lda (ZP_PTR_3),y
   cmp #$6E ; `n` character
   bne print__str8_check_backslash
   ; print an end of line character
   lda #$0D
   jsr CHROUT
   ldx #0
   iny
   bra print__str8_loop
print__str8_check_backslash:
   lda (ZP_PTR_3),y
   cmp #$5C ; backslash char
   bne print__str8_check_unhandled
   ; print out a backslash
   jsr CHROUT
   ldx #0
   iny
   bra print__str8_loop
print__str8_check_unhandled:
   ldx #0
   iny
   bra print__str8_loop
print__str8_unescaped:
   lda (ZP_PTR_3),y
   cmp #$5C ; backslash char
   bne print__str8_unescaped_print
   ; else: set escape flag and continue
   ldx #1
   iny
   bra print__str8_loop
print__str8_unescaped_print:
   jsr CHROUT
   iny
   bra print__str8_loop
print__str8_done:
   rts


_print__u16_x:
   ;-----------------------------------------------------;
   ; X = LOW BYTE NUMBER TO BE PRINTED                   ;
   ; Y = HIGH BYTE NUMBER TO BE PRINTED                  ;
   ;-----------------------------------------------------;
   txa
   sta ZP_PTR_1 ; store the low byte of the number
   tya
   sta ZP_PTR_1+1 ; store the high byte of the number

   jsr _print__u8_x ; print out high byte

   lda ZP_PTR_1 ; load low byte of the number
   jsr _print__u8_x ; print out low byte
   rts


_print__u8:
   ;-----------------------------------------------------;
   ; A = STARTS WITH NUMBER TO BE PRINTED                ;
   ;-----------------------------------------------------;
   ; r2 = v_0                                            ;
   ; r3 = v_F                                            ;
   ; r4 = v_trunc                                        ;
   ; r5 = n_digits                                       ;
   ; r6... = digits                                      ;
   ;-----------------------------------------------------;
   sta r2 ; v_0
   lda #0
   sta r5 ; n_digits

_print__u8__build_loop_check:
   lda r2 ; v_0
   cmp #0
   beq _print__u8__show

_print__u8__build_loop:
   ; A contains v_0
   jsr _div_by_10__u8
   sta r3 ; v_F
   jsr _mul_by_10__u8
   sta r4 ; v_trunc
   lda r2 ; v_0
   sec
   sbc r4 ; v_0 - v_trunc
   ; A, now contains the remainder; store the digit; increment n_digits
   ldx r5 ; n_digits
   sta r6,X ; digits
   inx
   stx r5 ; n_digits

   ; now set v_0 = v_F
   lda r3 ; v_F
   sta r2 ; v_0

   bra _print__u8__build_loop_check

_print__u8__show:
   lda r5 ; n_digits
   cmp #0
   bne _print__u8__show_nonzero
   ; else: value is zero
   lda #$30 ; `0`
   jsr CHROUT
   rts

_print__u8__show_nonzero:
   ldx r5 ; n_digits
   dex ; X -= 1

   ; load the digit value (reverse order)
   lda r6,X ; digits 

   clc ; clear carry
   adc #$30 ; point to 0 + value
   jsr CHROUT

   ; check if X == 0
   txa
   sta r5 ; n_digits
   cmp #0
   bne _print__u8__show_nonzero
   ; else: last digit printed
   rts


_print__u8_x:
   ;-----------------------------------------------------;
   ; A = STARTS WITH NUMBER TO BE PRINTED                ;
   ;-----------------------------------------------------;
   tax ; store A value within X
   ; isolate the upper nibble
   lsr
   lsr
   lsr
   lsr

   cmp #10 ; compare A with `10`
   bcc _print__u8_x__arabic_hi; if A < 10 goto `arabic_hi`

   ; digit is an alpha;
   ; SUBTRACT 10 FROM WORKING NUMBER ;
   sec ; set carry flag
   sbc #10 ; subtract `10` from A
   clc
   adc #97 ; add `97` to A
   jsr CHROUT
   bra _print__u8_x__low

_print__u8_x__arabic_hi:
   ;
   clc ; clear carry
   adc #$30 ; point to 0 + remainder
   jsr CHROUT

_print__u8_x__low:
   txa ; store X value within A
   ; isolate the lower nibble
   and #$0F

   cmp #10 ; compare A with `10`
   bcc _print__u8_x__arabic_low; if A < 10 goto `arabic_low`

   ; digit is an alpha;
   sbc #10 ; subtract `10` from A
   clc
   adc #97 ; add `97` to A
   jsr CHROUT
   bra _print__u8_x__out

_print__u8_x__arabic_low:
   ;
   clc ; clear carry
   adc #$30 ; point to 0 + remainder
   jsr CHROUT

_print__u8_x__out:
   rts


_ref__arr16:
   ; get the memory address for a supplied array index
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO RETURN POINTER.                ;
   ; ZP_PTR_2 = POINTS TO ARRAY POINTER.                 ;
   ; r0       = CONTAINS THE U16 INDEX POSITION.         ;
   ;-----------------------------------------------------;
   lda ZP_PTR_2
   sta ZP_PTR_3
   lda ZP_PTR_2+1
   sta ZP_PTR_3+1

   ; load the pointer to array/slice header
   ldy #0
   lda (ZP_PTR_3),y
   sta ZP_PTR_2
   iny
   lda (ZP_PTR_3),y
   sta ZP_PTR_2+1

   ; increment ZP_PTR_2 by 6 bytes; ZP2 pts to data_start
   clc
   lda ZP_PTR_2
   adc #6
   sta ZP_PTR_3
   lda ZP_PTR_2+1
   adc #0
   sta ZP_PTR_3+1

   ; load the pointer to array/slice data
   ldy #0
   lda (ZP_PTR_3),y
   sta ZP_PTR_2
   iny
   lda (ZP_PTR_3),y
   sta ZP_PTR_2+1

   ; now add the u16 index position; store to ZP_PTR_1
   ldy #0
   clc
   lda ZP_PTR_2
   adc r0
   sta (ZP_PTR_1),y
   iny
   lda ZP_PTR_2+1
   adc r0+1
   sta (ZP_PTR_1),y

   rts


_setout__file:
   ; change the default output to a file write
   ;-------------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO FILE PTR TO BE SET AS DEFAULT.   ;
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

   ; make sure `FILE` was open before changing the output
   ldy #6
   lda (ZP_PTR_1),y
   cmp #1
   bne _setout__file__error

   ; load channel number into A
   ldy #2
   lda (ZP_PTR_1),y
   tax
   jsr CHKOUT
   lda #0 ; error = FALSE
   rts

_setout__file__error:
   lda #1 ; error = TRUE
   rts


_setup__file:
   ; configure a file (prior to opening)
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO A FILE PTR TO BE CONFIGURED.   ;
   ; ZP_PTR_2 = POINTS TO A STRING PTR USED FOR FNAME.   ;
   ;-----------------------------------------------------;
   ; Get the location pointed to by the file pointer     ;
   ; (save it to ZP_PTR_1)                               ;
   ;-----------------------------------------------------;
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
   ;-----------------------------------------------------;
   ; Get the location pointed to by the str8 pointer     ;
   ; (save it to ZP_PTR_2)                               ;
   ;-----------------------------------------------------;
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

   ; ... f.mode = 1
   ldy #0
   lda #1
   sta (ZP_PTR_1),y
   ; ... f.device = 8
   iny
   lda #8
   sta (ZP_PTR_1),y
   ; ... f.channel = 1
   iny
   lda #1
   sta (ZP_PTR_1),y
   ; ... f.status = 0
   iny
   lda #1
   sta (ZP_PTR_1),y
   ; ... f.name = ...
   iny
   lda ZP_PTR_2
   sta (ZP_PTR_1),y
   iny
   lda ZP_PTR_2+1
   sta (ZP_PTR_1),y
   rts


_shutdown:
   ; shut off the system immediately
   ldx #$42
   ldy #$01
   lda #$00
   jsr $FEC9
   rts


;--------------------------------------------------------;
; MAIN FUNCTION                                          ;
;--------------------------------------------------------;
fn_main: 
   ; set output mode to ISO
   lda #$0F
   jsr BSOUT

   ; setup__file .f 'w' "@:03_array16__printall.utest"
   lda #<var__main__f
   sta ZP_PTR_1
   lda #>var__main__f
   sta ZP_PTR_1+1
   lda #<str8_0x0000
   sta ZP_PTR_2
   lda #>str8_0x0000
   sta ZP_PTR_2+1
   ldx #1
   jsr _setup__file

   ; open__file .f
   lda #<var__main__f
   sta ZP_PTR_1
   lda #>var__main__f
   sta ZP_PTR_1+1
   jsr _open__file
   sta var__main___error

   ; setout__file .f
   lda #<var__main__f
   sta ZP_PTR_1
   lda #>var__main__f
   sta ZP_PTR_1+1
   jsr _setout__file
   sta var__main___error

   ; print__str8 "#----------------------------------------#"
   lda #<str8_0x0001
   sta ZP_PTR_1
   lda #>str8_0x0001
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "# print all values from within the array #"
   lda #<str8_0x0002
   sta ZP_PTR_1
   lda #>str8_0x0002
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "#----------------------------------------#"
   lda #<str8_0x0001
   sta ZP_PTR_1
   lda #>str8_0x0001
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .stop 512
   lda #<512
   sta var__main__stop
   lda #>512
   sta var__main__stop+1

   ; equals__u16_u16 .ctr 0
   lda #<0
   sta var__main__ctr
   lda #>0
   sta var__main__ctr+1

   ; loop
loop_0x0000:
   ; eval_eq__u16 .cmpres .ctr .stop
   lda #<var__main__ctr
   sta ZP_PTR_1
   lda #>var__main__ctr
   sta ZP_PTR_1+1
   lda #<var__main__stop
   sta ZP_PTR_2
   lda #>var__main__stop
   sta ZP_PTR_2+1
   jsr _eval_eq__u16
   sta var__main__cmpres

   ; if .cmpres
   lda var__main__cmpres
   cmp #1
   beq if_0x0000_true
   jmp if_0x0000_else

if_0x0000_true:
   ; endloop
   jmp loop_0x0000_out
   ; endif
if_0x0000_else:
if_0x0000_out:

   ; print__u16_x .ctr
   ldx var__main__ctr
   ldy var__main__ctr+1
   jsr _print__u16_x

   ; print__str8 "  "
   lda #<str8_0x0003
   sta ZP_PTR_1
   lda #>str8_0x0003
   sta ZP_PTR_1+1
   jsr _print__str8

   ; ref__arr16 .ptr .array .ctr
   lda #<var__main__ptr
   sta ZP_PTR_1
   lda #>var__main__ptr
   sta ZP_PTR_1+1
   lda #<arr16__main__array
   sta ZP_PTR_2
   lda #>arr16__main__array
   sta ZP_PTR_2+1
   lda var__main__ctr
   sta r0
   lda var__main__ctr+1
   sta r0+1
   jsr _ref__arr16

   ; equals__u8_u8ptr .nxt .ptr
   lda var__main__ptr
   sta ZP_PTR_1
   lda var__main__ptr+1
   sta ZP_PTR_1+1
   ldy #0
   lda (ZP_PTR_1),y
   sta var__main__nxt

   ; print__u8 .nxt
   lda var__main__nxt
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; increment__u16 .ctr
   lda var__main__ctr
   clc ; clear carry
   adc #1
   sta var__main__ctr
   lda var__main__ctr+1
   adc #0
   sta var__main__ctr+1

   ; endloop
   jmp loop_0x0000
loop_0x0000_out:
   ; close__file .f
   lda #<var__main__f
   sta ZP_PTR_1
   lda #>var__main__f
   sta ZP_PTR_1+1
   jsr _close__file
   sta var__main___error

   ; shutdown
   jsr _shutdown

out_fn_main:
   rts


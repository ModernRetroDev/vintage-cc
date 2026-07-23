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

var__main__ctr: ; type: u8
   .byte $00

var__main__nxt: ; type: u8
   .byte $00

var__main__cmpres: ; type: u8
   .byte $00

var__main__ptr: ; type: ptr
   .byte $00, $00

str8_0x0000: ; type: str8
   .byte <(str8_0x0000+2), >(str8_0x0000+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $1B, $00 ; length (u16)
   .byte $1B, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0000+10), >(str8_0x0000+10) ; ptr_to_data (u16)
   ; data start
   .byte $40,$3A,$30,$32,$5F,$61,$72,$72,$61,$79
   .byte $5F,$5F,$6C,$6F,$61,$64,$73,$74,$6F,$72
   .byte $65,$2E,$75,$74,$65,$73,$74
   .byte $00 ; null terminator (u8)

str8_0x0001: ; type: str8
   .byte <(str8_0x0001+2), >(str8_0x0001+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2E, $00 ; length (u16)
   .byte $2E, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0001+10), >(str8_0x0001+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$23
   .byte $00 ; null terminator (u8)

str8_0x0002: ; type: str8
   .byte <(str8_0x0002+2), >(str8_0x0002+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2E, $00 ; length (u16)
   .byte $2E, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0002+10), >(str8_0x0002+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$20,$70,$72,$69,$6E,$74,$20,$69,$6E
   .byte $69,$74,$69,$61,$6C,$20,$76,$61,$6C,$75
   .byte $65,$73,$20,$66,$72,$6F,$6D,$20,$77,$69
   .byte $74,$68,$69,$6E,$20,$74,$68,$65,$20,$61
   .byte $72,$72,$61,$79,$20,$23
   .byte $00 ; null terminator (u8)

str8_0x0003: ; type: str8
   .byte <(str8_0x0003+2), >(str8_0x0003+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2E, $00 ; length (u16)
   .byte $2E, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0003+10), >(str8_0x0003+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$23
   .byte $00 ; null terminator (u8)

str8_0x0004: ; type: str8
   .byte <(str8_0x0004+2), >(str8_0x0004+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $02, $00 ; length (u16)
   .byte $02, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0004+10), >(str8_0x0004+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x0005: ; type: str8
   .byte <(str8_0x0005+2), >(str8_0x0005+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $24, $00 ; length (u16)
   .byte $24, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0005+10), >(str8_0x0005+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$23
   .byte $00 ; null terminator (u8)

str8_0x0006: ; type: str8
   .byte <(str8_0x0006+2), >(str8_0x0006+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $24, $00 ; length (u16)
   .byte $24, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0006+10), >(str8_0x0006+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$20,$61,$64,$64,$20,$31,$20,$74,$6F
   .byte $20,$61,$6C,$6C,$20,$76,$61,$6C,$75,$65
   .byte $73,$20,$6F,$66,$20,$74,$68,$65,$20,$61
   .byte $72,$72,$61,$79,$20,$23
   .byte $00 ; null terminator (u8)

str8_0x0007: ; type: str8
   .byte <(str8_0x0007+2), >(str8_0x0007+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $24, $00 ; length (u16)
   .byte $24, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0007+10), >(str8_0x0007+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$23
   .byte $00 ; null terminator (u8)

str8_0x0008: ; type: str8
   .byte <(str8_0x0008+2), >(str8_0x0008+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2C, $00 ; length (u16)
   .byte $2C, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0008+10), >(str8_0x0008+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$23
   .byte $00 ; null terminator (u8)

str8_0x0009: ; type: str8
   .byte <(str8_0x0009+2), >(str8_0x0009+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2C, $00 ; length (u16)
   .byte $2C, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0009+10), >(str8_0x0009+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$20,$70,$72,$69,$6E,$74,$20,$66,$69
   .byte $6E,$61,$6C,$20,$76,$61,$6C,$75,$65,$73
   .byte $20,$66,$72,$6F,$6D,$20,$77,$69,$74,$68
   .byte $69,$6E,$20,$74,$68,$65,$20,$61,$72,$72
   .byte $61,$79,$20,$23
   .byte $00 ; null terminator (u8)

str8_0x000A: ; type: str8
   .byte <(str8_0x000A+2), >(str8_0x000A+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2C, $00 ; length (u16)
   .byte $2C, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000A+10), >(str8_0x000A+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$23
   .byte $00 ; null terminator (u8)

str8_0x000B: ; type: str8
   .byte <(str8_0x000B+2), >(str8_0x000B+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $02, $00 ; length (u16)
   .byte $02, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000B+10), >(str8_0x000B+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$20
   .byte $00 ; null terminator (u8)

arr8__main__array: ; type: arr8__u8
   .byte <(arr8__main__array+2), >(arr8__main__array+2) ; ptr_addr (u16)
   .byte $01 ; array_type (u8)
   .byte $0A, $00 ; length (u16)
   .byte $0A, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(arr8__main__array+10), >(arr8__main__array+10) ; ptr_to_data (u16)
   ; data start
   .byte $02,$04,$06,$08,$0A,$0C,$0E,$10,$12,$14

;--------------------------------------------------------;
; BUILT-IN FUNCTIONS                                     ;
;--------------------------------------------------------;
.global _close__file
.global _div_by_10__u8
.global _mul_by_10__u8
.global _open__file
.global _print__endl
.global _print__str8
.global _print__u8
.global _ref__arr8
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

   ; load channel number into A
   ldy #2
   lda (ZP_PTR_1),y
   jsr CLOSE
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


_ref__arr8:
   ; get the memory address for a supplied array index
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO RETURN POINTER.                ;
   ; ZP_PTR_2 = POINTS TO ARRAY POINTER.                 ;
   ; r0       = CONTAINS THE U8 INDEX POSITION.          ;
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

   ; now add the u8 index position; store to ZP_PTR_1
   ldy #0
   clc
   lda ZP_PTR_2
   adc r0
   sta (ZP_PTR_1),y
   iny
   lda ZP_PTR_2+1
   adc #0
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

   ; load channel number into A
   ldy #2
   lda (ZP_PTR_1),y
   tax
   jsr CHKOUT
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

   ; setup__file .f 'w' "@:02_array__loadstore.utest"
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

   ; setout__file .f
   lda #<var__main__f
   sta ZP_PTR_1
   lda #>var__main__f
   sta ZP_PTR_1+1
   jsr _setout__file

   ; print__str8 "#--------------------------------------------#"
   lda #<str8_0x0001
   sta ZP_PTR_1
   lda #>str8_0x0001
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "# print initial values from within the array #"
   lda #<str8_0x0002
   sta ZP_PTR_1
   lda #>str8_0x0002
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "#--------------------------------------------#"
   lda #<str8_0x0003
   sta ZP_PTR_1
   lda #>str8_0x0003
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .ctr 0
   lda #0
   sta var__main__ctr

   ; loop
loop_0x0000:
   ; eval_eq__u8 .cmpres .ctr 10
   lda var__main__ctr
   cmp #10
   beq eval_0x0000
   lda #0; false
   bra eval_0x0000_out
eval_0x0000:
   lda #1; true
eval_0x0000_out:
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

   ; print__u8 .ctr
   lda var__main__ctr
   jsr _print__u8

   ; print__str8 "  "
   lda #<str8_0x0004
   sta ZP_PTR_1
   lda #>str8_0x0004
   sta ZP_PTR_1+1
   jsr _print__str8

   ; ref__arr8 .ptr .array .ctr
   lda #<var__main__ptr
   sta ZP_PTR_1
   lda #>var__main__ptr
   sta ZP_PTR_1+1
   lda #<arr8__main__array
   sta ZP_PTR_2
   lda #>arr8__main__array
   sta ZP_PTR_2+1
   lda var__main__ctr
   sta r0
   jsr _ref__arr8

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

   ; increment__u8 .ctr
   lda var__main__ctr
   clc ; clear carry
   adc #1
   sta var__main__ctr

   ; endloop
   jmp loop_0x0000
loop_0x0000_out:
   ; print__str8 "#----------------------------------#"
   lda #<str8_0x0005
   sta ZP_PTR_1
   lda #>str8_0x0005
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "# add 1 to all values of the array #"
   lda #<str8_0x0006
   sta ZP_PTR_1
   lda #>str8_0x0006
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "#----------------------------------#"
   lda #<str8_0x0007
   sta ZP_PTR_1
   lda #>str8_0x0007
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .ctr 0
   lda #0
   sta var__main__ctr

   ; loop
loop_0x0001:
   ; eval_eq__u8 .cmpres .ctr 10
   lda var__main__ctr
   cmp #10
   beq eval_0x0001
   lda #0; false
   bra eval_0x0001_out
eval_0x0001:
   lda #1; true
eval_0x0001_out:
   sta var__main__cmpres

   ; if .cmpres
   lda var__main__cmpres
   cmp #1
   beq if_0x0001_true
   jmp if_0x0001_else

if_0x0001_true:
   ; endloop
   jmp loop_0x0001_out
   ; endif
if_0x0001_else:
if_0x0001_out:

   ; ref__arr8 .ptr .array .ctr
   lda #<var__main__ptr
   sta ZP_PTR_1
   lda #>var__main__ptr
   sta ZP_PTR_1+1
   lda #<arr8__main__array
   sta ZP_PTR_2
   lda #>arr8__main__array
   sta ZP_PTR_2+1
   lda var__main__ctr
   sta r0
   jsr _ref__arr8

   ; equals__u8_u8ptr .nxt .ptr
   lda var__main__ptr
   sta ZP_PTR_1
   lda var__main__ptr+1
   sta ZP_PTR_1+1
   ldy #0
   lda (ZP_PTR_1),y
   sta var__main__nxt

   ; increment__u8 .nxt
   lda var__main__nxt
   clc ; clear carry
   adc #1
   sta var__main__nxt

   ; print__u8 .nxt
   lda var__main__nxt
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8ptr_u8 .ptr .nxt
   lda var__main__ptr
   sta ZP_PTR_1
   lda var__main__ptr+1
   sta ZP_PTR_1+1
   ldy #0
   lda var__main__nxt
   sta (ZP_PTR_1),y

   ; increment__u8 .ctr
   lda var__main__ctr
   clc ; clear carry
   adc #1
   sta var__main__ctr

   ; endloop
   jmp loop_0x0001
loop_0x0001_out:
   ; print__str8 "#------------------------------------------#"
   lda #<str8_0x0008
   sta ZP_PTR_1
   lda #>str8_0x0008
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "# print final values from within the array #"
   lda #<str8_0x0009
   sta ZP_PTR_1
   lda #>str8_0x0009
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "#------------------------------------------#"
   lda #<str8_0x000A
   sta ZP_PTR_1
   lda #>str8_0x000A
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .ctr 0
   lda #0
   sta var__main__ctr

   ; loop
loop_0x0002:
   ; eval_eq__u8 .cmpres .ctr 10
   lda var__main__ctr
   cmp #10
   beq eval_0x0002
   lda #0; false
   bra eval_0x0002_out
eval_0x0002:
   lda #1; true
eval_0x0002_out:
   sta var__main__cmpres

   ; if .cmpres
   lda var__main__cmpres
   cmp #1
   beq if_0x0002_true
   jmp if_0x0002_else

if_0x0002_true:
   ; endloop
   jmp loop_0x0002_out
   ; endif
if_0x0002_else:
if_0x0002_out:

   ; print__u8 .ctr
   lda var__main__ctr
   jsr _print__u8

   ; print__str8 "  "
   lda #<str8_0x000B
   sta ZP_PTR_1
   lda #>str8_0x000B
   sta ZP_PTR_1+1
   jsr _print__str8

   ; ref__arr8 .ptr .array .ctr
   lda #<var__main__ptr
   sta ZP_PTR_1
   lda #>var__main__ptr
   sta ZP_PTR_1+1
   lda #<arr8__main__array
   sta ZP_PTR_2
   lda #>arr8__main__array
   sta ZP_PTR_2+1
   lda var__main__ctr
   sta r0
   jsr _ref__arr8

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

   ; increment__u8 .ctr
   lda var__main__ctr
   clc ; clear carry
   adc #1
   sta var__main__ctr

   ; endloop
   jmp loop_0x0002
loop_0x0002_out:
   ; close__file .f
   lda #<var__main__f
   sta ZP_PTR_1
   lda #>var__main__f
   sta ZP_PTR_1+1
   jsr _close__file

   ; shutdown
   jsr _shutdown

out_fn_main:
   rts


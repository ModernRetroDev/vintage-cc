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

var__main__cmpres: ; type: u8
   .byte $00

var__main___error: ; type: bool
   .byte $00

str8_0x0000: ; type: str8
   .byte <(str8_0x0000+2), >(str8_0x0000+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $16, $00 ; length (u16)
   .byte $16, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0000+10), >(str8_0x0000+10) ; ptr_to_data (u16)
   ; data start
   .byte $40,$3A,$30,$31,$5F,$65,$76,$61,$6C,$5F
   .byte $75,$38,$5F,$5F,$65,$71,$2E,$75,$74,$65
   .byte $73,$74
   .byte $00 ; null terminator (u8)

str8_0x0001: ; type: str8
   .byte <(str8_0x0001+2), >(str8_0x0001+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $22, $00 ; length (u16)
   .byte $22, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0001+10), >(str8_0x0001+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$23
   .byte $00 ; null terminator (u8)

str8_0x0002: ; type: str8
   .byte <(str8_0x0002+2), >(str8_0x0002+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $22, $00 ; length (u16)
   .byte $22, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0002+10), >(str8_0x0002+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$20,$65,$76,$61,$6C,$75,$61,$74,$69
   .byte $6F,$6E,$20,$6F,$66,$20,$65,$71,$75,$61
   .byte $6C,$69,$74,$79,$20,$63,$68,$65,$63,$6B
   .byte $73,$20,$20,$23
   .byte $00 ; null terminator (u8)

str8_0x0003: ; type: str8
   .byte <(str8_0x0003+2), >(str8_0x0003+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $0C, $00 ; length (u16)
   .byte $0C, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0003+10), >(str8_0x0003+10) ; ptr_to_data (u16)
   ; data start
   .byte $69,$66,$20,$28,$35,$20,$3D,$3D,$20,$35
   .byte $29,$3A
   .byte $00 ; null terminator (u8)

str8_0x0004: ; type: str8
   .byte <(str8_0x0004+2), >(str8_0x0004+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $13, $00 ; length (u16)
   .byte $13, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0004+10), >(str8_0x0004+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$20,$20,$61,$3A,$20,$5B,$69,$66,$20
   .byte $77,$61,$73,$20,$74,$72,$75,$65,$5D
   .byte $00 ; null terminator (u8)

str8_0x0005: ; type: str8
   .byte <(str8_0x0005+2), >(str8_0x0005+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $14, $00 ; length (u16)
   .byte $14, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0005+10), >(str8_0x0005+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$20,$20,$61,$3A,$20,$5B,$69,$66,$20
   .byte $77,$61,$73,$20,$66,$61,$6C,$73,$65,$5D
   .byte $00 ; null terminator (u8)

str8_0x0006: ; type: str8
   .byte <(str8_0x0006+2), >(str8_0x0006+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $0C, $00 ; length (u16)
   .byte $0C, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0006+10), >(str8_0x0006+10) ; ptr_to_data (u16)
   ; data start
   .byte $69,$66,$20,$28,$35,$20,$3D,$3D,$20,$36
   .byte $29,$3A
   .byte $00 ; null terminator (u8)

str8_0x0007: ; type: str8
   .byte <(str8_0x0007+2), >(str8_0x0007+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $13, $00 ; length (u16)
   .byte $13, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0007+10), >(str8_0x0007+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$20,$20,$62,$3A,$20,$5B,$69,$66,$20
   .byte $77,$61,$73,$20,$74,$72,$75,$65,$5D
   .byte $00 ; null terminator (u8)

str8_0x0008: ; type: str8
   .byte <(str8_0x0008+2), >(str8_0x0008+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $14, $00 ; length (u16)
   .byte $14, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0008+10), >(str8_0x0008+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$20,$20,$62,$3A,$20,$5B,$69,$66,$20
   .byte $77,$61,$73,$20,$66,$61,$6C,$73,$65,$5D
   .byte $00 ; null terminator (u8)

;--------------------------------------------------------;
; BUILT-IN FUNCTIONS                                     ;
;--------------------------------------------------------;
.global _close__file
.global _open__file
.global _print__endl
.global _print__str8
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

   ; setup__file .f 'w' "@:01_eval_u8__eq.utest"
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

   ; print__str8 "#--------------------------------#"
   lda #<str8_0x0001
   sta ZP_PTR_1
   lda #>str8_0x0001
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "# evaluation of equality checks  #"
   lda #<str8_0x0002
   sta ZP_PTR_1
   lda #>str8_0x0002
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "#--------------------------------#"
   lda #<str8_0x0001
   sta ZP_PTR_1
   lda #>str8_0x0001
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "if (5 == 5):"
   lda #<str8_0x0003
   sta ZP_PTR_1
   lda #>str8_0x0003
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; eval_eq__u8 .cmpres 5 5
   lda #1; always true
   sta var__main__cmpres

   ; if .cmpres
   lda var__main__cmpres
   cmp #1
   beq if_0x0000_true
   jmp if_0x0000_else

if_0x0000_true:
   ; print__str8 "   a: [if was true]"
   lda #<str8_0x0004
   sta ZP_PTR_1
   lda #>str8_0x0004
   sta ZP_PTR_1+1
   jsr _print__str8

   ; endif (skip to out)
   jmp if_0x0000_out

if_0x0000_else:
   ; print__str8 "   a: [if was false]"
   lda #<str8_0x0005
   sta ZP_PTR_1
   lda #>str8_0x0005
   sta ZP_PTR_1+1
   jsr _print__str8

   ; endif
if_0x0000_out:

   ; print__endl
   jsr _print__endl

   ; print__endl
   jsr _print__endl

   ; print__str8 "if (5 == 6):"
   lda #<str8_0x0006
   sta ZP_PTR_1
   lda #>str8_0x0006
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; eval_eq__u8 .cmpres .cmpres 5
   lda var__main__cmpres
   cmp #5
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
   beq if_0x0001_true
   jmp if_0x0001_else

if_0x0001_true:
   ; print__str8 "   b: [if was true]"
   lda #<str8_0x0007
   sta ZP_PTR_1
   lda #>str8_0x0007
   sta ZP_PTR_1+1
   jsr _print__str8

   ; endif (skip to out)
   jmp if_0x0001_out

if_0x0001_else:
   ; print__str8 "   b: [if was false]"
   lda #<str8_0x0008
   sta ZP_PTR_1
   lda #>str8_0x0008
   sta ZP_PTR_1+1
   jsr _print__str8

   ; endif
if_0x0001_out:

   ; print__endl
   jsr _print__endl

   ; print__endl
   jsr _print__endl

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


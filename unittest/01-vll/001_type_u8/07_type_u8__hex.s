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

var__main__a: ; type: u8
   .byte $00

var__main__b: ; type: u8
   .byte $00

var__main___error: ; type: bool
   .byte $00

str8_0x0000: ; type: str8
   .byte <(str8_0x0000+2), >(str8_0x0000+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $17, $00 ; length (u16)
   .byte $17, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0000+10), >(str8_0x0000+10) ; ptr_to_data (u16)
   ; data start
   .byte $40,$3A,$30,$37,$5F,$74,$79,$70,$65,$5F
   .byte $75,$38,$5F,$5F,$68,$65,$78,$2E,$75,$74
   .byte $65,$73,$74
   .byte $00 ; null terminator (u8)

str8_0x0001: ; type: str8
   .byte <(str8_0x0001+2), >(str8_0x0001+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2B, $00 ; length (u16)
   .byte $2B, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0001+10), >(str8_0x0001+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$23
   .byte $00 ; null terminator (u8)

str8_0x0002: ; type: str8
   .byte <(str8_0x0002+2), >(str8_0x0002+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $2B, $00 ; length (u16)
   .byte $2B, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0002+10), >(str8_0x0002+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$20,$75,$38,$20,$73,$70,$65,$63,$69
   .byte $66,$69,$65,$64,$20,$61,$73,$20,$68,$65
   .byte $78,$61,$64,$65,$63,$69,$6D,$61,$6C,$20
   .byte $6E,$75,$6D,$62,$65,$72,$73,$20,$20,$20
   .byte $20,$20,$23
   .byte $00 ; null terminator (u8)

str8_0x0003: ; type: str8
   .byte <(str8_0x0003+2), >(str8_0x0003+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $27, $00 ; length (u16)
   .byte $27, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0003+10), >(str8_0x0003+10) ; ptr_to_data (u16)
   ; data start
   .byte $2A,$2A,$2A,$20,$70,$72,$69,$6E,$74,$20
   .byte $6F,$75,$74,$20,$61,$20,$66,$65,$77,$20
   .byte $62,$69,$6E,$61,$72,$79,$20,$75,$38,$20
   .byte $76,$61,$6C,$75,$65,$73,$2A,$2A,$2A
   .byte $00 ; null terminator (u8)

str8_0x0004: ; type: str8
   .byte <(str8_0x0004+2), >(str8_0x0004+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $11, $00 ; length (u16)
   .byte $11, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0004+10), >(str8_0x0004+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$30,$30,$20,$28,$30
   .byte $29,$20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0005: ; type: str8
   .byte <(str8_0x0005+2), >(str8_0x0005+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $11, $00 ; length (u16)
   .byte $11, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0005+10), >(str8_0x0005+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$30,$31,$20,$28,$31
   .byte $29,$20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0006: ; type: str8
   .byte <(str8_0x0006+2), >(str8_0x0006+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $11, $00 ; length (u16)
   .byte $11, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0006+10), >(str8_0x0006+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$30,$32,$20,$28,$32
   .byte $29,$20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0007: ; type: str8
   .byte <(str8_0x0007+2), >(str8_0x0007+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $11, $00 ; length (u16)
   .byte $11, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0007+10), >(str8_0x0007+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$30,$34,$20,$28,$34
   .byte $29,$20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0008: ; type: str8
   .byte <(str8_0x0008+2), >(str8_0x0008+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $11, $00 ; length (u16)
   .byte $11, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0008+10), >(str8_0x0008+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$30,$38,$20,$28,$38
   .byte $29,$20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0009: ; type: str8
   .byte <(str8_0x0009+2), >(str8_0x0009+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0009+10), >(str8_0x0009+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$31,$30,$20,$28,$31
   .byte $36,$29,$20,$3A,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x000A: ; type: str8
   .byte <(str8_0x000A+2), >(str8_0x000A+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000A+10), >(str8_0x000A+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$32,$30,$20,$28,$33
   .byte $32,$29,$20,$3A,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x000B: ; type: str8
   .byte <(str8_0x000B+2), >(str8_0x000B+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000B+10), >(str8_0x000B+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$34,$30,$20,$28,$36
   .byte $34,$29,$20,$3A,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x000C: ; type: str8
   .byte <(str8_0x000C+2), >(str8_0x000C+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $0F, $00 ; length (u16)
   .byte $0F, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000C+10), >(str8_0x000C+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$38,$30,$20,$28,$31
   .byte $32,$38,$29,$3A,$20
   .byte $00 ; null terminator (u8)

str8_0x000D: ; type: str8
   .byte <(str8_0x000D+2), >(str8_0x000D+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $0F, $00 ; length (u16)
   .byte $0F, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000D+10), >(str8_0x000D+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$46,$46,$20,$28,$32
   .byte $35,$35,$29,$3A,$20
   .byte $00 ; null terminator (u8)

str8_0x000E: ; type: str8
   .byte <(str8_0x000E+2), >(str8_0x000E+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $3A, $00 ; length (u16)
   .byte $3A, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000E+10), >(str8_0x000E+10) ; ptr_to_data (u16)
   ; data start
   .byte $2A,$2A,$2A,$20,$70,$72,$69,$6E,$74,$20
   .byte $6F,$75,$74,$20,$61,$20,$66,$65,$77,$20
   .byte $62,$69,$6E,$61,$72,$79,$20,$75,$38,$20
   .byte $76,$61,$6C,$75,$65,$73,$3B,$20,$6E,$6F
   .byte $20,$6C,$65,$61,$64,$69,$6E,$67,$20,$7A
   .byte $65,$72,$6F,$73,$20,$2A,$2A,$2A
   .byte $00 ; null terminator (u8)

str8_0x000F: ; type: str8
   .byte <(str8_0x000F+2), >(str8_0x000F+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000F+10), >(str8_0x000F+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$30,$20,$28,$30,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0010: ; type: str8
   .byte <(str8_0x0010+2), >(str8_0x0010+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0010+10), >(str8_0x0010+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$31,$20,$28,$31,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0011: ; type: str8
   .byte <(str8_0x0011+2), >(str8_0x0011+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0011+10), >(str8_0x0011+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$32,$20,$28,$32,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0012: ; type: str8
   .byte <(str8_0x0012+2), >(str8_0x0012+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0012+10), >(str8_0x0012+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$33,$20,$28,$33,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0013: ; type: str8
   .byte <(str8_0x0013+2), >(str8_0x0013+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0013+10), >(str8_0x0013+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$34,$20,$28,$34,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0014: ; type: str8
   .byte <(str8_0x0014+2), >(str8_0x0014+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0014+10), >(str8_0x0014+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$35,$20,$28,$35,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0015: ; type: str8
   .byte <(str8_0x0015+2), >(str8_0x0015+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0015+10), >(str8_0x0015+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$36,$20,$28,$36,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0016: ; type: str8
   .byte <(str8_0x0016+2), >(str8_0x0016+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0016+10), >(str8_0x0016+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$37,$20,$28,$37,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0017: ; type: str8
   .byte <(str8_0x0017+2), >(str8_0x0017+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0017+10), >(str8_0x0017+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$38,$20,$28,$38,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0018: ; type: str8
   .byte <(str8_0x0018+2), >(str8_0x0018+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0018+10), >(str8_0x0018+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$39,$20,$28,$39,$29
   .byte $20,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0019: ; type: str8
   .byte <(str8_0x0019+2), >(str8_0x0019+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0019+10), >(str8_0x0019+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$41,$20,$28,$31,$30
   .byte $29,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001A: ; type: str8
   .byte <(str8_0x001A+2), >(str8_0x001A+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001A+10), >(str8_0x001A+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$42,$20,$28,$31,$31
   .byte $29,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001B: ; type: str8
   .byte <(str8_0x001B+2), >(str8_0x001B+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001B+10), >(str8_0x001B+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$43,$20,$28,$31,$32
   .byte $29,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001C: ; type: str8
   .byte <(str8_0x001C+2), >(str8_0x001C+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001C+10), >(str8_0x001C+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$44,$20,$28,$31,$33
   .byte $29,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001D: ; type: str8
   .byte <(str8_0x001D+2), >(str8_0x001D+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001D+10), >(str8_0x001D+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$45,$20,$28,$31,$34
   .byte $29,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001E: ; type: str8
   .byte <(str8_0x001E+2), >(str8_0x001E+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $10, $00 ; length (u16)
   .byte $10, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001E+10), >(str8_0x001E+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$78,$46,$20,$28,$31,$35
   .byte $29,$20,$3A,$20,$20,$20
   .byte $00 ; null terminator (u8)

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

   ; setup__file .f 'w' "@:07_type_u8__hex.utest"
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

   ; print__str8 "#-----------------------------------------#"
   lda #<str8_0x0001
   sta ZP_PTR_1
   lda #>str8_0x0001
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "# u8 specified as hexadecimal numbers     #"
   lda #<str8_0x0002
   sta ZP_PTR_1
   lda #>str8_0x0002
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "#-----------------------------------------#"
   lda #<str8_0x0001
   sta ZP_PTR_1
   lda #>str8_0x0001
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__endl
   jsr _print__endl

   ; print__str8 "*** print out a few binary u8 values***"
   lda #<str8_0x0003
   sta ZP_PTR_1
   lda #>str8_0x0003
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x00
   lda #0
   sta var__main__a

   ; print__str8 " * 0x00 (0)  :   "
   lda #<str8_0x0004
   sta ZP_PTR_1
   lda #>str8_0x0004
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x01
   lda #1
   sta var__main__a

   ; print__str8 " * 0x01 (1)  :   "
   lda #<str8_0x0005
   sta ZP_PTR_1
   lda #>str8_0x0005
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x02
   lda #2
   sta var__main__a

   ; print__str8 " * 0x02 (2)  :   "
   lda #<str8_0x0006
   sta ZP_PTR_1
   lda #>str8_0x0006
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x04
   lda #4
   sta var__main__a

   ; print__str8 " * 0x04 (4)  :   "
   lda #<str8_0x0007
   sta ZP_PTR_1
   lda #>str8_0x0007
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x08
   lda #8
   sta var__main__a

   ; print__str8 " * 0x08 (8)  :   "
   lda #<str8_0x0008
   sta ZP_PTR_1
   lda #>str8_0x0008
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x10
   lda #16
   sta var__main__a

   ; print__str8 " * 0x10 (16) :  "
   lda #<str8_0x0009
   sta ZP_PTR_1
   lda #>str8_0x0009
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x20
   lda #32
   sta var__main__a

   ; print__str8 " * 0x20 (32) :  "
   lda #<str8_0x000A
   sta ZP_PTR_1
   lda #>str8_0x000A
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x40
   lda #64
   sta var__main__a

   ; print__str8 " * 0x40 (64) :  "
   lda #<str8_0x000B
   sta ZP_PTR_1
   lda #>str8_0x000B
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x80
   lda #128
   sta var__main__a

   ; print__str8 " * 0x80 (128): "
   lda #<str8_0x000C
   sta ZP_PTR_1
   lda #>str8_0x000C
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0xFF
   lda #255
   sta var__main__a

   ; print__str8 " * 0xFF (255): "
   lda #<str8_0x000D
   sta ZP_PTR_1
   lda #>str8_0x000D
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; print__endl
   jsr _print__endl

   ; print__str8 "*** print out a few binary u8 values; no leading zeros ***"
   lda #<str8_0x000E
   sta ZP_PTR_1
   lda #>str8_0x000E
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x0
   lda #0
   sta var__main__a

   ; print__str8 " * 0x0 (0)  :   "
   lda #<str8_0x000F
   sta ZP_PTR_1
   lda #>str8_0x000F
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x1
   lda #1
   sta var__main__a

   ; print__str8 " * 0x1 (1)  :   "
   lda #<str8_0x0010
   sta ZP_PTR_1
   lda #>str8_0x0010
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x2
   lda #2
   sta var__main__a

   ; print__str8 " * 0x2 (2)  :   "
   lda #<str8_0x0011
   sta ZP_PTR_1
   lda #>str8_0x0011
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x3
   lda #3
   sta var__main__a

   ; print__str8 " * 0x3 (3)  :   "
   lda #<str8_0x0012
   sta ZP_PTR_1
   lda #>str8_0x0012
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x4
   lda #4
   sta var__main__a

   ; print__str8 " * 0x4 (4)  :   "
   lda #<str8_0x0013
   sta ZP_PTR_1
   lda #>str8_0x0013
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x5
   lda #5
   sta var__main__a

   ; print__str8 " * 0x5 (5)  :   "
   lda #<str8_0x0014
   sta ZP_PTR_1
   lda #>str8_0x0014
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x6
   lda #6
   sta var__main__a

   ; print__str8 " * 0x6 (6)  :   "
   lda #<str8_0x0015
   sta ZP_PTR_1
   lda #>str8_0x0015
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x7
   lda #7
   sta var__main__a

   ; print__str8 " * 0x7 (7)  :   "
   lda #<str8_0x0016
   sta ZP_PTR_1
   lda #>str8_0x0016
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x8
   lda #8
   sta var__main__a

   ; print__str8 " * 0x8 (8)  :   "
   lda #<str8_0x0017
   sta ZP_PTR_1
   lda #>str8_0x0017
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0x9
   lda #9
   sta var__main__a

   ; print__str8 " * 0x9 (9)  :   "
   lda #<str8_0x0018
   sta ZP_PTR_1
   lda #>str8_0x0018
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0xA
   lda #10
   sta var__main__a

   ; print__str8 " * 0xA (10) :   "
   lda #<str8_0x0019
   sta ZP_PTR_1
   lda #>str8_0x0019
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0xB
   lda #11
   sta var__main__a

   ; print__str8 " * 0xB (11) :   "
   lda #<str8_0x001A
   sta ZP_PTR_1
   lda #>str8_0x001A
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0xC
   lda #12
   sta var__main__a

   ; print__str8 " * 0xC (12) :   "
   lda #<str8_0x001B
   sta ZP_PTR_1
   lda #>str8_0x001B
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0xD
   lda #13
   sta var__main__a

   ; print__str8 " * 0xD (13) :   "
   lda #<str8_0x001C
   sta ZP_PTR_1
   lda #>str8_0x001C
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0xE
   lda #14
   sta var__main__a

   ; print__str8 " * 0xE (14) :   "
   lda #<str8_0x001D
   sta ZP_PTR_1
   lda #>str8_0x001D
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

   ; print__endl
   jsr _print__endl

   ; equals__u8_u8 .a 0xF
   lda #15
   sta var__main__a

   ; print__str8 " * 0xF (15) :   "
   lda #<str8_0x001E
   sta ZP_PTR_1
   lda #>str8_0x001E
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u8 .a
   lda var__main__a
   jsr _print__u8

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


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

var__main__a: ; type: u16
   .byte $00, $00

var__main___error: ; type: bool
   .byte $00

str8_0x0000: ; type: str8
   .byte <(str8_0x0000+2), >(str8_0x0000+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $1B, $00 ; length (u16)
   .byte $1B, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0000+10), >(str8_0x0000+10) ; ptr_to_data (u16)
   ; data start
   .byte $40,$3A,$30,$37,$5F,$74,$79,$70,$65,$5F
   .byte $75,$31,$36,$5F,$5F,$62,$69,$6E,$61,$72
   .byte $79,$2E,$75,$74,$65,$73,$74
   .byte $00 ; null terminator (u8)

str8_0x0001: ; type: str8
   .byte <(str8_0x0001+2), >(str8_0x0001+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $27, $00 ; length (u16)
   .byte $27, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0001+10), >(str8_0x0001+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D
   .byte $2D,$2D,$2D,$2D,$2D,$2D,$2D,$2D,$23
   .byte $00 ; null terminator (u8)

str8_0x0002: ; type: str8
   .byte <(str8_0x0002+2), >(str8_0x0002+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $27, $00 ; length (u16)
   .byte $27, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0002+10), >(str8_0x0002+10) ; ptr_to_data (u16)
   ; data start
   .byte $23,$20,$75,$31,$36,$20,$73,$70,$65,$63
   .byte $69,$66,$69,$65,$64,$20,$61,$73,$20,$62
   .byte $69,$6E,$61,$72,$79,$20,$6E,$75,$6D,$62
   .byte $65,$72,$73,$20,$20,$20,$20,$20,$23
   .byte $00 ; null terminator (u8)

str8_0x0003: ; type: str8
   .byte <(str8_0x0003+2), >(str8_0x0003+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $30, $00 ; length (u16)
   .byte $30, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0003+10), >(str8_0x0003+10) ; ptr_to_data (u16)
   ; data start
   .byte $2A,$2A,$2A,$20,$70,$72,$69,$6E,$74,$20
   .byte $6F,$75,$74,$20,$61,$20,$66,$65,$77,$20
   .byte $62,$69,$6E,$61,$72,$79,$20,$75,$38,$20
   .byte $76,$61,$6C,$75,$65,$73,$20,$28,$61,$73
   .byte $20,$75,$31,$36,$29,$2A,$2A,$2A
   .byte $00 ; null terminator (u8)

str8_0x0004: ; type: str8
   .byte <(str8_0x0004+2), >(str8_0x0004+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $17, $00 ; length (u16)
   .byte $17, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0004+10), >(str8_0x0004+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$20,$28,$30,$29,$20,$20,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0005: ; type: str8
   .byte <(str8_0x0005+2), >(str8_0x0005+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $17, $00 ; length (u16)
   .byte $17, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0005+10), >(str8_0x0005+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$31,$20,$28,$31,$29,$20,$20,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0006: ; type: str8
   .byte <(str8_0x0006+2), >(str8_0x0006+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $17, $00 ; length (u16)
   .byte $17, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0006+10), >(str8_0x0006+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$31,$30,$20,$28,$32,$29,$20,$20,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0007: ; type: str8
   .byte <(str8_0x0007+2), >(str8_0x0007+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $17, $00 ; length (u16)
   .byte $17, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0007+10), >(str8_0x0007+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $31,$30,$30,$20,$28,$34,$29,$20,$20,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0008: ; type: str8
   .byte <(str8_0x0008+2), >(str8_0x0008+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $17, $00 ; length (u16)
   .byte $17, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0008+10), >(str8_0x0008+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$31
   .byte $30,$30,$30,$20,$28,$38,$29,$20,$20,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0009: ; type: str8
   .byte <(str8_0x0009+2), >(str8_0x0009+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $16, $00 ; length (u16)
   .byte $16, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0009+10), >(str8_0x0009+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$31,$30
   .byte $30,$30,$30,$20,$28,$31,$36,$29,$20,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x000A: ; type: str8
   .byte <(str8_0x000A+2), >(str8_0x000A+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $16, $00 ; length (u16)
   .byte $16, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000A+10), >(str8_0x000A+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$31,$30,$30
   .byte $30,$30,$30,$20,$28,$33,$32,$29,$20,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x000B: ; type: str8
   .byte <(str8_0x000B+2), >(str8_0x000B+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $16, $00 ; length (u16)
   .byte $16, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000B+10), >(str8_0x000B+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$31,$30,$30,$30
   .byte $30,$30,$30,$20,$28,$36,$34,$29,$20,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x000C: ; type: str8
   .byte <(str8_0x000C+2), >(str8_0x000C+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $15, $00 ; length (u16)
   .byte $15, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000C+10), >(str8_0x000C+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$30,$20,$28,$31,$32,$38,$29,$3A
   .byte $20
   .byte $00 ; null terminator (u8)

str8_0x000D: ; type: str8
   .byte <(str8_0x000D+2), >(str8_0x000D+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $15, $00 ; length (u16)
   .byte $15, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000D+10), >(str8_0x000D+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$31,$31,$31,$31
   .byte $31,$31,$31,$20,$28,$32,$35,$35,$29,$3A
   .byte $20
   .byte $00 ; null terminator (u8)

str8_0x000E: ; type: str8
   .byte <(str8_0x000E+2), >(str8_0x000E+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $43, $00 ; length (u16)
   .byte $43, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000E+10), >(str8_0x000E+10) ; ptr_to_data (u16)
   ; data start
   .byte $2A,$2A,$2A,$20,$70,$72,$69,$6E,$74,$20
   .byte $6F,$75,$74,$20,$61,$20,$66,$65,$77,$20
   .byte $62,$69,$6E,$61,$72,$79,$20,$75,$38,$20
   .byte $76,$61,$6C,$75,$65,$73,$20,$28,$61,$73
   .byte $20,$75,$31,$36,$29,$3B,$20,$6E,$6F,$20
   .byte $6C,$65,$61,$64,$69,$6E,$67,$20,$7A,$65
   .byte $72,$6F,$73,$20,$2A,$2A,$2A
   .byte $00 ; null terminator (u8)

str8_0x000F: ; type: str8
   .byte <(str8_0x000F+2), >(str8_0x000F+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $14, $00 ; length (u16)
   .byte $14, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x000F+10), >(str8_0x000F+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$20,$20,$20,$20
   .byte $20,$20,$20,$28,$30,$29,$20,$3A,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0010: ; type: str8
   .byte <(str8_0x0010+2), >(str8_0x0010+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $14, $00 ; length (u16)
   .byte $14, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0010+10), >(str8_0x0010+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$20,$20,$20,$20
   .byte $20,$20,$20,$28,$31,$29,$20,$3A,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0011: ; type: str8
   .byte <(str8_0x0011+2), >(str8_0x0011+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $14, $00 ; length (u16)
   .byte $14, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0011+10), >(str8_0x0011+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$20,$20,$20
   .byte $20,$20,$20,$28,$32,$29,$20,$3A,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0012: ; type: str8
   .byte <(str8_0x0012+2), >(str8_0x0012+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $14, $00 ; length (u16)
   .byte $14, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0012+10), >(str8_0x0012+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$20,$20
   .byte $20,$20,$20,$28,$34,$29,$20,$3A,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0013: ; type: str8
   .byte <(str8_0x0013+2), >(str8_0x0013+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $14, $00 ; length (u16)
   .byte $14, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0013+10), >(str8_0x0013+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$20
   .byte $20,$20,$20,$28,$38,$29,$20,$3A,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0014: ; type: str8
   .byte <(str8_0x0014+2), >(str8_0x0014+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $13, $00 ; length (u16)
   .byte $13, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0014+10), >(str8_0x0014+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $20,$20,$20,$28,$31,$36,$29,$3A,$20
   .byte $00 ; null terminator (u8)

str8_0x0015: ; type: str8
   .byte <(str8_0x0015+2), >(str8_0x0015+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $13, $00 ; length (u16)
   .byte $13, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0015+10), >(str8_0x0015+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$20,$20,$28,$33,$32,$29,$3A,$20
   .byte $00 ; null terminator (u8)

str8_0x0016: ; type: str8
   .byte <(str8_0x0016+2), >(str8_0x0016+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $13, $00 ; length (u16)
   .byte $13, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0016+10), >(str8_0x0016+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$20,$28,$36,$34,$29,$3A,$20
   .byte $00 ; null terminator (u8)

str8_0x0017: ; type: str8
   .byte <(str8_0x0017+2), >(str8_0x0017+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $28, $00 ; length (u16)
   .byte $28, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0017+10), >(str8_0x0017+10) ; ptr_to_data (u16)
   ; data start
   .byte $2A,$2A,$2A,$20,$70,$72,$69,$6E,$74,$20
   .byte $6F,$75,$74,$20,$61,$20,$66,$65,$77,$20
   .byte $62,$69,$6E,$61,$72,$79,$20,$75,$31,$36
   .byte $20,$76,$61,$6C,$75,$65,$73,$2A,$2A,$2A
   .byte $00 ; null terminator (u8)

str8_0x0018: ; type: str8
   .byte <(str8_0x0018+2), >(str8_0x0018+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $23, $00 ; length (u16)
   .byte $23, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0018+10), >(str8_0x0018+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$30,$29,$20,$20,$20,$20,$3A
   .byte $20,$20,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0019: ; type: str8
   .byte <(str8_0x0019+2), >(str8_0x0019+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $23, $00 ; length (u16)
   .byte $23, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0019+10), >(str8_0x0019+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $31,$20,$28,$31,$29,$20,$20,$20,$20,$3A
   .byte $20,$20,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001A: ; type: str8
   .byte <(str8_0x001A+2), >(str8_0x001A+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $23, $00 ; length (u16)
   .byte $23, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001A+10), >(str8_0x001A+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$31
   .byte $30,$20,$28,$32,$29,$20,$20,$20,$20,$3A
   .byte $20,$20,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001B: ; type: str8
   .byte <(str8_0x001B+2), >(str8_0x001B+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $23, $00 ; length (u16)
   .byte $23, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001B+10), >(str8_0x001B+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$31,$30
   .byte $30,$20,$28,$34,$29,$20,$20,$20,$20,$3A
   .byte $20,$20,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001C: ; type: str8
   .byte <(str8_0x001C+2), >(str8_0x001C+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $23, $00 ; length (u16)
   .byte $23, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001C+10), >(str8_0x001C+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$31,$30,$30
   .byte $30,$20,$28,$38,$29,$20,$20,$20,$20,$3A
   .byte $20,$20,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001D: ; type: str8
   .byte <(str8_0x001D+2), >(str8_0x001D+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $22, $00 ; length (u16)
   .byte $22, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001D+10), >(str8_0x001D+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$31,$30,$30,$30
   .byte $30,$20,$28,$31,$36,$29,$20,$20,$20,$3A
   .byte $20,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001E: ; type: str8
   .byte <(str8_0x001E+2), >(str8_0x001E+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $22, $00 ; length (u16)
   .byte $22, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001E+10), >(str8_0x001E+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$31,$30,$30,$30,$30
   .byte $30,$20,$28,$33,$32,$29,$20,$20,$20,$3A
   .byte $20,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x001F: ; type: str8
   .byte <(str8_0x001F+2), >(str8_0x001F+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $22, $00 ; length (u16)
   .byte $22, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x001F+10), >(str8_0x001F+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$31,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$36,$34,$29,$20,$20,$20,$3A
   .byte $20,$20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0020: ; type: str8
   .byte <(str8_0x0020+2), >(str8_0x0020+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $21, $00 ; length (u16)
   .byte $21, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0020+10), >(str8_0x0020+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$30,$31,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$31,$32,$38,$29,$20,$20,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0021: ; type: str8
   .byte <(str8_0x0021+2), >(str8_0x0021+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $21, $00 ; length (u16)
   .byte $21, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0021+10), >(str8_0x0021+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$30,$31,$30,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$32,$35,$36,$29,$20,$20,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0022: ; type: str8
   .byte <(str8_0x0022+2), >(str8_0x0022+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $21, $00 ; length (u16)
   .byte $21, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0022+10), >(str8_0x0022+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $30,$31,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$35,$31,$32,$29,$20,$20,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x0023: ; type: str8
   .byte <(str8_0x0023+2), >(str8_0x0023+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $20, $00 ; length (u16)
   .byte $20, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0023+10), >(str8_0x0023+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$30
   .byte $31,$30,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$31,$30,$32,$34,$29,$20,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x0024: ; type: str8
   .byte <(str8_0x0024+2), >(str8_0x0024+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $20, $00 ; length (u16)
   .byte $20, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0024+10), >(str8_0x0024+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$30,$31
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$32,$30,$34,$38,$29,$20,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x0025: ; type: str8
   .byte <(str8_0x0025+2), >(str8_0x0025+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $20, $00 ; length (u16)
   .byte $20, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0025+10), >(str8_0x0025+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$30,$31,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$34,$30,$39,$36,$29,$20,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x0026: ; type: str8
   .byte <(str8_0x0026+2), >(str8_0x0026+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $20, $00 ; length (u16)
   .byte $20, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0026+10), >(str8_0x0026+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$30,$31,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$38,$31,$39,$32,$29,$20,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x0027: ; type: str8
   .byte <(str8_0x0027+2), >(str8_0x0027+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $1F, $00 ; length (u16)
   .byte $1F, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0027+10), >(str8_0x0027+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$30,$31,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$31,$36,$33,$38,$34,$29,$3A
   .byte $20
   .byte $00 ; null terminator (u8)

str8_0x0028: ; type: str8
   .byte <(str8_0x0028+2), >(str8_0x0028+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $1F, $00 ; length (u16)
   .byte $1F, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0028+10), >(str8_0x0028+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $30,$20,$28,$33,$32,$37,$36,$38,$29,$3A
   .byte $20
   .byte $00 ; null terminator (u8)

str8_0x0029: ; type: str8
   .byte <(str8_0x0029+2), >(str8_0x0029+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $1F, $00 ; length (u16)
   .byte $1F, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0029+10), >(str8_0x0029+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$31,$31,$31,$31
   .byte $31,$31,$31,$31,$31,$31,$31,$31,$31,$31
   .byte $31,$20,$28,$36,$35,$35,$33,$35,$29,$3A
   .byte $20
   .byte $00 ; null terminator (u8)

str8_0x002A: ; type: str8
   .byte <(str8_0x002A+2), >(str8_0x002A+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $34, $00 ; length (u16)
   .byte $34, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x002A+10), >(str8_0x002A+10) ; ptr_to_data (u16)
   ; data start
   .byte $2A,$2A,$2A,$20,$70,$72,$69,$6E,$74,$20
   .byte $6F,$75,$74,$20,$61,$20,$66,$65,$77,$20
   .byte $62,$69,$6E,$61,$72,$79,$20,$75,$31,$36
   .byte $3B,$20,$6E,$6F,$20,$6C,$65,$61,$64,$69
   .byte $6E,$67,$20,$7A,$65,$72,$6F,$73,$20,$2A
   .byte $2A,$2A
   .byte $00 ; null terminator (u8)

str8_0x002B: ; type: str8
   .byte <(str8_0x002B+2), >(str8_0x002B+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $21, $00 ; length (u16)
   .byte $21, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x002B+10), >(str8_0x002B+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$20,$20,$20,$20,$20,$20
   .byte $20,$20,$20,$20,$28,$32,$35,$36,$29,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x002C: ; type: str8
   .byte <(str8_0x002C+2), >(str8_0x002C+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $21, $00 ; length (u16)
   .byte $21, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x002C+10), >(str8_0x002C+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$20,$20,$20,$20,$20
   .byte $20,$20,$20,$20,$28,$35,$31,$32,$29,$3A
   .byte $20,$20,$20
   .byte $00 ; null terminator (u8)

str8_0x002D: ; type: str8
   .byte <(str8_0x002D+2), >(str8_0x002D+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $20, $00 ; length (u16)
   .byte $20, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x002D+10), >(str8_0x002D+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$20,$20,$20,$20
   .byte $20,$20,$20,$28,$31,$30,$32,$34,$29,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x002E: ; type: str8
   .byte <(str8_0x002E+2), >(str8_0x002E+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $20, $00 ; length (u16)
   .byte $20, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x002E+10), >(str8_0x002E+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$20,$20,$20
   .byte $20,$20,$20,$28,$32,$30,$34,$38,$29,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x002F: ; type: str8
   .byte <(str8_0x002F+2), >(str8_0x002F+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $20, $00 ; length (u16)
   .byte $20, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x002F+10), >(str8_0x002F+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$20,$20
   .byte $20,$20,$20,$28,$34,$30,$39,$36,$29,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x0030: ; type: str8
   .byte <(str8_0x0030+2), >(str8_0x0030+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $20, $00 ; length (u16)
   .byte $20, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0030+10), >(str8_0x0030+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$20
   .byte $20,$20,$20,$28,$38,$31,$39,$32,$29,$3A
   .byte $20,$20
   .byte $00 ; null terminator (u8)

str8_0x0031: ; type: str8
   .byte <(str8_0x0031+2), >(str8_0x0031+2) ; ptr_addr (u16)
   .byte $01 ; str_type (u8)
   .byte $1F, $00 ; length (u16)
   .byte $1F, $00 ; alloc (u16)
   .byte $01 ; element size (u8)
   .byte <(str8_0x0031+10), >(str8_0x0031+10) ; ptr_to_data (u16)
   ; data start
   .byte $20,$2A,$20,$30,$62,$31,$30,$30,$30,$30
   .byte $30,$30,$30,$30,$30,$30,$30,$30,$30,$30
   .byte $20,$20,$28,$31,$36,$33,$38,$34,$29,$3A
   .byte $20
   .byte $00 ; null terminator (u8)

;--------------------------------------------------------;
; BUILT-IN FUNCTIONS                                     ;
;--------------------------------------------------------;
.global _close__file
.global _div_by_10__u16
.global _eval_gteq__u16
.global _eval_lt__u16
.global _minus_equals__u16_u16
.global _mul_by_10__u16
.global _open__file
.global _print__endl
.global _print__str8
.global _print__u16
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


_div_by_10__u16:
   ;-----------------------------------------------------;
   ; A = LOW BYTE NUMBER TO BE DIVIDED BY 10             ;
   ; X = HIGH BYTE NUMBER TO BE DIVIDED BY 10            ;
   ;-----------------------------------------------------;
   ; Clobbers X, Y, r0, r1, r2, ZP_PTR_1, ZP_PTR_2       ;
   ;-----------------------------------------------------;
   ; Y  = loop iteration counter.                        ;
   ; r0 = tens; 10's multiple.                           ;
   ; r1 = res; result of V/10.                           ;
   ; r2 = val; working copy of V.                        ;
   ;-----------------------------------------------------;
   ; Result is stored within A and X as it came in.      ;
   ;-----------------------------------------------------;
   ; r2 = V_0
   sta r2L ; val_L
   txa
   sta r2H ; val_H
   ldy #0 ; Y = iteration ctr
   ; r1 = result; starts as a zero
   lda #0
   sta r1L ; res_L
   sta r1H ; res_H

   ; load 10 << 4; store in r0H
   lda #0
   sta r0L ; tens_L
   lda #160
   sta r0H ; tens_H

   ; set ZP_PTR_1 to r2 (val)
   lda #<r2
   sta ZP_PTR_1
   lda #>r2
   sta ZP_PTR_1+1

   ; set ZP_PTR_2 to r0 (tens)
   lda #<r0
   sta ZP_PTR_2
   lda #>r0
   sta ZP_PTR_2+1

_div_by_10__u16__loop__check:
   ; check if iteration ctr is zero
   tya
   cmp #13
   bne _div_by_10__u16__loop
   ; else: the loop is now over
   lda r1L ; res_L
   ldx r1H ; res_H
   rts

_div_by_10__u16__loop:
   ; shift result value
   asl r1L ; res_L
   rol r1H ; res_H

   ; store Y into X before calling `eval_gteq` or `minus_equals`
   tya
   tax
   ; check if value >= tens
   jsr _eval_gteq__u16 ; compares ZP_PTR_1 to ZP_PTR_2; 0/1 in A
   cmp #1

   beq _div_by_10__u16__loop__gteq
   bra _div_by_10__u16__loop__shift_inc

_div_by_10__u16__loop__gteq:

   ; subtract 10's multiple from remainder
   jsr _minus_equals__u16_u16 ; subtracts ZP_PTR_2 from ZP_PTR_1; clobbers Y
   ; add to the result
   lda r1L ; res_L
   ora #%00000001
   sta r1L ; res_L

_div_by_10__u16__loop__shift_inc:
   ; shift tens value down
   lda r0H
   clc
   ror
   sta r0H
   lda r0L
   ror
   sta r0L
   ; restore Y from X
   txa
   tay
   ;
   iny
   bra _div_by_10__u16__loop__check


_eval_gteq__u16:
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO VALUE ONE.                     ;
   ; ZP_PTR_2 = POINTS TO VALUE TWO.                     ;
   ;-----------------------------------------------------;
   jsr _eval_lt__u16
   ; flip the value returned by `<`
   eor #1
   rts


_eval_lt__u16:
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO VALUE ONE.                     ;
   ; ZP_PTR_2 = POINTS TO VALUE TWO.                     ;
   ;-----------------------------------------------------;
   ; compare high byte first
   ldy #1
   lda (ZP_PTR_1),y
   cmp (ZP_PTR_2),y
   bcc _eval_lt__u16__true   ; high-byte is less than; exit now
   beq _eval_lt__u16__byte_2 ; high-byte is same.. check low-byte
   ; high byte greater-than; exit now
   lda #0
   bra _eval_lt__u16__out

_eval_lt__u16__byte_2:
   ; now compare the low bytes
   ldy #0
   lda (ZP_PTR_1),y
   cmp (ZP_PTR_2),y
   bcc _eval_lt__u16__true
   ; low byte not less-than; exit now
   lda #0
   bra _eval_lt__u16__out
_eval_lt__u16__true:
   lda #1
_eval_lt__u16__out:
   rts


_minus_equals__u16_u16:
   ;-----------------------------------------------------;
   ; Subtracts a U16 in `ZP_PTR_2` from a U16.           ;
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO U16 VALUE BEING REDUCED.       ;
   ; ZP_PTR_2 = POINTS TO U16 VALUE BEING SUBTRACTED.    ;
   ;-----------------------------------------------------;
   ; subtract the low byte
   ldy #0
   lda (ZP_PTR_1),y
   sec
   sbc (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   ; carry over to high byte
   ldy #1
   lda (ZP_PTR_1),y
   sbc (ZP_PTR_2),y
   sta (ZP_PTR_1),y
   rts

_minus_equals__u16_u16d:
   ;-----------------------------------------------------;
   ; Subtracts a U16 in registers `A,X` from a U16.      ;
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO U16 VALUE BEING REDUCED.       ;
   ; A = LOW BYTE OF U16 VALUE BEING SUBTRACTED          ;
   ; X = HIGH BYTE OF U16 VALUE BEING SUBTRACTED         ;
   ;-----------------------------------------------------;
   ; Clobbers:                                           ;
   ; ZP_PTR_2                                            ;
   ;-----------------------------------------------------;
   ; subtract the low byte
   sta ZP_PTR_2
   ldy #0
   lda (ZP_PTR_1),y
   sec
   sbc ZP_PTR_2
   sta (ZP_PTR_1),y
   ; carry over to high byte
   txa
   sta ZP_PTR_2
   ldy #1
   lda (ZP_PTR_1),y
   sbc ZP_PTR_2
   sta (ZP_PTR_1),y
   rts


_mul_by_10__u16:
   ;-----------------------------------------------------;
   ; A = LOW BYTE NUMBER TO BE MULTIPLIED BY 10          ;
   ; X = HIGH BYTE NUMBER TO BE MULTIPLIED BY 10         ;
   ;-----------------------------------------------------;
   ; Clobbers X, r0, r1                                  ;
   ;-----------------------------------------------------;
   ; r0 = val_x8/res; working copy of V.                 ;
   ; r1 = val_x2; working copy of V.                     ;
   ;-----------------------------------------------------;
   ; r0 = val
   sta r0L ; val_L
   txa
   sta r0H ; val_H

   ; multiply value r0 by 2
   lda r0L
   asl
   sta r0L
   lda r0H
   rol
   sta r0H

   ; copy shifted value to r1
   lda r0L
   sta r1L ; val_x2_L
   lda r0H
   sta r1H ; val_x2_H

   ; multiply value in r0 by 4
   lda r0L
   asl
   sta r0L
   lda r0H
   rol
   sta r0H

   lda r0L
   asl
   sta r0L
   lda r0H
   rol
   sta r0H

   ; now add r1 to r0
   ; -- low byte
   clc
   lda r0L
   adc r1L
   sta r0L
   ; -- high byte
   lda r0H
   adc r1H
   sta r0H

   lda r0L
   ldx r0H

   ; `A` and `X`; now store the low and high bytes, respectively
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


_print__u16:
   ;-----------------------------------------------------;
   ; X = LOW BYTE NUMBER TO BE PRINTED                   ;
   ; Y = HIGH BYTE NUMBER TO BE PRINTED                  ;
   ;-----------------------------------------------------;
   ; r3 = v_0                                            ;
   ; r4 = v_F                                            ;
   ; r5 = v_trunc                                        ;
   ; r6 = n_digits                                       ;
   ; r7... = digits                                      ;
   ;-----------------------------------------------------;
   stx r3L ; v_0_L
   sty r3H ; v_0_H
   lda #0
   sta r6 ; n_digits

_print__u16__build_loop_check:
   lda r3H ; v_0_H
   cmp #0
   bne _print__u16__build_loop
   lda r3L
   cmp #0
   beq _print__u16__show

_print__u16__build_loop:
   ; load r3L,r3H into A and X, respectively
   lda r3L ; v_0_L
   ldx r3H ; v_0_H
   jsr _div_by_10__u16

   sta r4L ; v_F_L
   stx r4H ; v_F_H

   jsr _mul_by_10__u16
   ; `A,X` now contains the truncated value
   sta r5L ; v_trunc_L

   ; calculate: v_0 - v_trunc (low byte only)
   sec
   lda r3L ; v_0_L
   sbc r5L ; v_trunc_L

   ; A, now contains the remainder; store the digit; increment n_digits
   ldx r6 ; n_digits
   sta r7,X ; digits
   inx
   stx r6 ; n_digits

   ; now set v_0 = v_F
   lda r4L ; v_F_L
   sta r3L ; v_0_L
   lda r4H ; v_F_H
   sta r3H ; v_0_H

   bra _print__u16__build_loop_check

_print__u16__show:
   lda r6 ; n_digits
   cmp #0
   bne _print__u16__show_nonzero
   ; else: value is zero
   lda #$30 ; `0`
   jsr CHROUT
   rts

_print__u16__show_nonzero:
   ldx r6 ; n_digits
   dex ; X -= 1

   ; load the digit value (reverse order)
   lda r7,X ; digits 

   clc ; clear carry
   adc #$30 ; point to 0 + value
   jsr CHROUT

   ; check if X == 0
   txa
   sta r6 ; n_digits
   cmp #0
   bne _print__u16__show_nonzero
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

   ; setup__file .f 'w' "@:07_type_u16__binary.utest"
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

   ; print__str8 "#-------------------------------------#"
   lda #<str8_0x0001
   sta ZP_PTR_1
   lda #>str8_0x0001
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "# u16 specified as binary numbers     #"
   lda #<str8_0x0002
   sta ZP_PTR_1
   lda #>str8_0x0002
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__str8 "#-------------------------------------#"
   lda #<str8_0x0001
   sta ZP_PTR_1
   lda #>str8_0x0001
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; print__endl
   jsr _print__endl

   ; print__str8 "*** print out a few binary u8 values (as u16)***"
   lda #<str8_0x0003
   sta ZP_PTR_1
   lda #>str8_0x0003
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b00000000
   lda #<0
   sta var__main__a
   lda #>0
   sta var__main__a+1

   ; print__str8 " * 0b00000000 (0)  :   "
   lda #<str8_0x0004
   sta ZP_PTR_1
   lda #>str8_0x0004
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b00000001
   lda #<1
   sta var__main__a
   lda #>1
   sta var__main__a+1

   ; print__str8 " * 0b00000001 (1)  :   "
   lda #<str8_0x0005
   sta ZP_PTR_1
   lda #>str8_0x0005
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b00000010
   lda #<2
   sta var__main__a
   lda #>2
   sta var__main__a+1

   ; print__str8 " * 0b00000010 (2)  :   "
   lda #<str8_0x0006
   sta ZP_PTR_1
   lda #>str8_0x0006
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b00000100
   lda #<4
   sta var__main__a
   lda #>4
   sta var__main__a+1

   ; print__str8 " * 0b00000100 (4)  :   "
   lda #<str8_0x0007
   sta ZP_PTR_1
   lda #>str8_0x0007
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b00001000
   lda #<8
   sta var__main__a
   lda #>8
   sta var__main__a+1

   ; print__str8 " * 0b00001000 (8)  :   "
   lda #<str8_0x0008
   sta ZP_PTR_1
   lda #>str8_0x0008
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b00010000
   lda #<16
   sta var__main__a
   lda #>16
   sta var__main__a+1

   ; print__str8 " * 0b00010000 (16) :  "
   lda #<str8_0x0009
   sta ZP_PTR_1
   lda #>str8_0x0009
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b00100000
   lda #<32
   sta var__main__a
   lda #>32
   sta var__main__a+1

   ; print__str8 " * 0b00100000 (32) :  "
   lda #<str8_0x000A
   sta ZP_PTR_1
   lda #>str8_0x000A
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b01000000
   lda #<64
   sta var__main__a
   lda #>64
   sta var__main__a+1

   ; print__str8 " * 0b01000000 (64) :  "
   lda #<str8_0x000B
   sta ZP_PTR_1
   lda #>str8_0x000B
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b10000000
   lda #<128
   sta var__main__a
   lda #>128
   sta var__main__a+1

   ; print__str8 " * 0b10000000 (128): "
   lda #<str8_0x000C
   sta ZP_PTR_1
   lda #>str8_0x000C
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b11111111
   lda #<255
   sta var__main__a
   lda #>255
   sta var__main__a+1

   ; print__str8 " * 0b11111111 (255): "
   lda #<str8_0x000D
   sta ZP_PTR_1
   lda #>str8_0x000D
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; print__endl
   jsr _print__endl

   ; print__str8 "*** print out a few binary u8 values (as u16); no leading zeros ***"
   lda #<str8_0x000E
   sta ZP_PTR_1
   lda #>str8_0x000E
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0
   lda #<0
   sta var__main__a
   lda #>0
   sta var__main__a+1

   ; print__str8 " * 0b0       (0) :  "
   lda #<str8_0x000F
   sta ZP_PTR_1
   lda #>str8_0x000F
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b1
   lda #<1
   sta var__main__a
   lda #>1
   sta var__main__a+1

   ; print__str8 " * 0b1       (1) :  "
   lda #<str8_0x0010
   sta ZP_PTR_1
   lda #>str8_0x0010
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b10
   lda #<2
   sta var__main__a
   lda #>2
   sta var__main__a+1

   ; print__str8 " * 0b10      (2) :  "
   lda #<str8_0x0011
   sta ZP_PTR_1
   lda #>str8_0x0011
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b100
   lda #<4
   sta var__main__a
   lda #>4
   sta var__main__a+1

   ; print__str8 " * 0b100     (4) :  "
   lda #<str8_0x0012
   sta ZP_PTR_1
   lda #>str8_0x0012
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b1000
   lda #<8
   sta var__main__a
   lda #>8
   sta var__main__a+1

   ; print__str8 " * 0b1000    (8) :  "
   lda #<str8_0x0013
   sta ZP_PTR_1
   lda #>str8_0x0013
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b10000
   lda #<16
   sta var__main__a
   lda #>16
   sta var__main__a+1

   ; print__str8 " * 0b10000   (16): "
   lda #<str8_0x0014
   sta ZP_PTR_1
   lda #>str8_0x0014
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b100000
   lda #<32
   sta var__main__a
   lda #>32
   sta var__main__a+1

   ; print__str8 " * 0b100000  (32): "
   lda #<str8_0x0015
   sta ZP_PTR_1
   lda #>str8_0x0015
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b1000000
   lda #<64
   sta var__main__a
   lda #>64
   sta var__main__a+1

   ; print__str8 " * 0b1000000 (64): "
   lda #<str8_0x0016
   sta ZP_PTR_1
   lda #>str8_0x0016
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; print__endl
   jsr _print__endl

   ; print__str8 "*** print out a few binary u16 values***"
   lda #<str8_0x0017
   sta ZP_PTR_1
   lda #>str8_0x0017
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000000000000
   lda #<0
   sta var__main__a
   lda #>0
   sta var__main__a+1

   ; print__str8 " * 0b0000000000000000 (0)    :     "
   lda #<str8_0x0018
   sta ZP_PTR_1
   lda #>str8_0x0018
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000000000001
   lda #<1
   sta var__main__a
   lda #>1
   sta var__main__a+1

   ; print__str8 " * 0b0000000000000001 (1)    :     "
   lda #<str8_0x0019
   sta ZP_PTR_1
   lda #>str8_0x0019
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000000000010
   lda #<2
   sta var__main__a
   lda #>2
   sta var__main__a+1

   ; print__str8 " * 0b0000000000000010 (2)    :     "
   lda #<str8_0x001A
   sta ZP_PTR_1
   lda #>str8_0x001A
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000000000100
   lda #<4
   sta var__main__a
   lda #>4
   sta var__main__a+1

   ; print__str8 " * 0b0000000000000100 (4)    :     "
   lda #<str8_0x001B
   sta ZP_PTR_1
   lda #>str8_0x001B
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000000001000
   lda #<8
   sta var__main__a
   lda #>8
   sta var__main__a+1

   ; print__str8 " * 0b0000000000001000 (8)    :     "
   lda #<str8_0x001C
   sta ZP_PTR_1
   lda #>str8_0x001C
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000000010000
   lda #<16
   sta var__main__a
   lda #>16
   sta var__main__a+1

   ; print__str8 " * 0b0000000000010000 (16)   :    "
   lda #<str8_0x001D
   sta ZP_PTR_1
   lda #>str8_0x001D
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000000100000
   lda #<32
   sta var__main__a
   lda #>32
   sta var__main__a+1

   ; print__str8 " * 0b0000000000100000 (32)   :    "
   lda #<str8_0x001E
   sta ZP_PTR_1
   lda #>str8_0x001E
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000001000000
   lda #<64
   sta var__main__a
   lda #>64
   sta var__main__a+1

   ; print__str8 " * 0b0000000001000000 (64)   :    "
   lda #<str8_0x001F
   sta ZP_PTR_1
   lda #>str8_0x001F
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000010000000
   lda #<128
   sta var__main__a
   lda #>128
   sta var__main__a+1

   ; print__str8 " * 0b0000000010000000 (128)  :   "
   lda #<str8_0x0020
   sta ZP_PTR_1
   lda #>str8_0x0020
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000000100000000
   lda #<256
   sta var__main__a
   lda #>256
   sta var__main__a+1

   ; print__str8 " * 0b0000000100000000 (256)  :   "
   lda #<str8_0x0021
   sta ZP_PTR_1
   lda #>str8_0x0021
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000001000000000
   lda #<512
   sta var__main__a
   lda #>512
   sta var__main__a+1

   ; print__str8 " * 0b0000001000000000 (512)  :   "
   lda #<str8_0x0022
   sta ZP_PTR_1
   lda #>str8_0x0022
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000010000000000
   lda #<1024
   sta var__main__a
   lda #>1024
   sta var__main__a+1

   ; print__str8 " * 0b0000010000000000 (1024) :  "
   lda #<str8_0x0023
   sta ZP_PTR_1
   lda #>str8_0x0023
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0000100000000000
   lda #<2048
   sta var__main__a
   lda #>2048
   sta var__main__a+1

   ; print__str8 " * 0b0000100000000000 (2048) :  "
   lda #<str8_0x0024
   sta ZP_PTR_1
   lda #>str8_0x0024
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0001000000000000
   lda #<4096
   sta var__main__a
   lda #>4096
   sta var__main__a+1

   ; print__str8 " * 0b0001000000000000 (4096) :  "
   lda #<str8_0x0025
   sta ZP_PTR_1
   lda #>str8_0x0025
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0010000000000000
   lda #<8192
   sta var__main__a
   lda #>8192
   sta var__main__a+1

   ; print__str8 " * 0b0010000000000000 (8192) :  "
   lda #<str8_0x0026
   sta ZP_PTR_1
   lda #>str8_0x0026
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b0100000000000000
   lda #<16384
   sta var__main__a
   lda #>16384
   sta var__main__a+1

   ; print__str8 " * 0b0100000000000000 (16384): "
   lda #<str8_0x0027
   sta ZP_PTR_1
   lda #>str8_0x0027
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b1000000000000000
   lda #<32768
   sta var__main__a
   lda #>32768
   sta var__main__a+1

   ; print__str8 " * 0b1000000000000000 (32768): "
   lda #<str8_0x0028
   sta ZP_PTR_1
   lda #>str8_0x0028
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b1111111111111111
   lda #<65535
   sta var__main__a
   lda #>65535
   sta var__main__a+1

   ; print__str8 " * 0b1111111111111111 (65535): "
   lda #<str8_0x0029
   sta ZP_PTR_1
   lda #>str8_0x0029
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; print__endl
   jsr _print__endl

   ; print__str8 "*** print out a few binary u16; no leading zeros ***"
   lda #<str8_0x002A
   sta ZP_PTR_1
   lda #>str8_0x002A
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b100000000
   lda #<256
   sta var__main__a
   lda #>256
   sta var__main__a+1

   ; print__str8 " * 0b100000000          (256):   "
   lda #<str8_0x002B
   sta ZP_PTR_1
   lda #>str8_0x002B
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b1000000000
   lda #<512
   sta var__main__a
   lda #>512
   sta var__main__a+1

   ; print__str8 " * 0b1000000000         (512):   "
   lda #<str8_0x002C
   sta ZP_PTR_1
   lda #>str8_0x002C
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b10000000000
   lda #<1024
   sta var__main__a
   lda #>1024
   sta var__main__a+1

   ; print__str8 " * 0b10000000000       (1024):  "
   lda #<str8_0x002D
   sta ZP_PTR_1
   lda #>str8_0x002D
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b100000000000
   lda #<2048
   sta var__main__a
   lda #>2048
   sta var__main__a+1

   ; print__str8 " * 0b100000000000      (2048):  "
   lda #<str8_0x002E
   sta ZP_PTR_1
   lda #>str8_0x002E
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b1000000000000
   lda #<4096
   sta var__main__a
   lda #>4096
   sta var__main__a+1

   ; print__str8 " * 0b1000000000000     (4096):  "
   lda #<str8_0x002F
   sta ZP_PTR_1
   lda #>str8_0x002F
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b10000000000000
   lda #<8192
   sta var__main__a
   lda #>8192
   sta var__main__a+1

   ; print__str8 " * 0b10000000000000    (8192):  "
   lda #<str8_0x0030
   sta ZP_PTR_1
   lda #>str8_0x0030
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b100000000000000
   lda #<16384
   sta var__main__a
   lda #>16384
   sta var__main__a+1

   ; print__str8 " * 0b100000000000000  (16384): "
   lda #<str8_0x0031
   sta ZP_PTR_1
   lda #>str8_0x0031
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

   ; print__endl
   jsr _print__endl

   ; equals__u16_u16 .a 0b1000000000000000
   lda #<32768
   sta var__main__a
   lda #>32768
   sta var__main__a+1

   ; print__str8 " * 0b1000000000000000 (32768): "
   lda #<str8_0x0028
   sta ZP_PTR_1
   lda #>str8_0x0028
   sta ZP_PTR_1+1
   jsr _print__str8

   ; print__u16 .a
   ldx var__main__a
   ldy var__main__a+1
   jsr _print__u16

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


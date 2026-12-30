;[BUILTIN-BLOCK-START]
;========================================================;
; Commodore 64 Platform Includes                         ;
;--------------------------------------------------------;
; Based on information from the "Commodore 64            ;
; Programmer's Reference Guide" ISBN 0-672-22056-3       ;
;========================================================;

;--------------------------------------------------------;
; 16-bit registers (r0-r15)                              ;
;--------------------------------------------------------;
r0  = $02
r0L = $02
r0H = $03

r1  = $04
r1L = $04
r1H = $05

r2  = $06
r2L = $06
r2H = $07

r3  = $08
r3L = $08
r3H = $09

r4  = $0A
r4L = $0A
r4H = $0B

r5  = $0C
r5L = $0C
r5H = $0D

r6  = $0E
r6L = $0E
r6H = $0F

r7  = $10
r7L = $10
r7H = $11

r8  = $12
r8L = $12
r8H = $13

r9  = $14
r9L = $14
r9H = $15

r10  = $16
r10L = $16
r10H = $17

r11  = $18
r11L = $18
r11H = $19

r12  = $1A
r12L = $1A
r12H = $1B

r13  = $1C
r13L = $1C
r13H = $1D

r14  = $1E
r14L = $1E
r14H = $1F

r15  = $20
r15L = $20
r15H = $21

;--------------------------------------------------------;
; Zero-Page Pointers                                     ;
;--------------------------------------------------------;
ZP_PTR_1 = $7E
ZP_PTR_2 = $22
ZP_PTR_3 = $24
ZP_PTR_4 = $26

;--------------------------------------------------------;
; C64 KERNAL API                                         ;
;--------------------------------------------------------;
CINT   = $FF81
IOINIT = $FF84
RAMTAS = $FF87
RESTOR = $FF8A
VECTOR = $FF8D
SETMSG = $FF90
SECOND = $FF93
TKSA   = $FF96
MEMTOP = $FF99
MEMBOT = $FF9C
SCNKEY = $FF9F
SETTMO = $FFA2
ACPTR  = $FFA5
CIOUT  = $FFA8
UNTLK  = $FFAB
UNLSN  = $FFAE
LISTEN = $FFB1
TALK   = $FFB4
READST = $FFB7
SETLFS = $FFBA
SETNAM = $FFBD
OPEN   = $FFC0
CLOSE  = $FFC3
CHKIN  = $FFC6
CHKOUT = $FFC9
CLRCHN = $FFCC
CHRIN  = $FFCF
CHROUT = $FFD2
LOAD   = $FFD5
SAVE   = $FFD8
SETTIM = $FFDB
RDTIM  = $FFE1
STOP   = $FFE1
GETIN  = $FFE4
CLALL  = $FFE7
UDTIM  = $FFEA
SCREEN = $FFED
PLOT   = $FFF0
IOBASE = $FFF3

;--------------------------------------------------------;
; Start of Code                                          ;
;--------------------------------------------------------;
.org $080D
.segment "STARTUP"
.segment "INIT"
.segment "ONCE"
.segment "CODE"

   jmp fn_main

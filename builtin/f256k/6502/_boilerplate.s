;[BUILTIN-BLOCK-START]
; Zero-Page Registers
r0  = $10
r1  = $12
r2  = $14
r3  = $16
r4  = $18
r5  = $1A
r6  = $1C
r7  = $1E
r8  = $20
r9  = $22
r10 = $24
r11 = $26
r12 = $28
r13 = $2A
r14 = $2C
r15 = $2E

r0L  = $10
r0H  = $11
r1L  = $12
r1H  = $13
r2L  = $14
r2H  = $15
r3L  = $16
r3H  = $17
r4L  = $18
r4H  = $19
r5L  = $1A
r5H  = $1B
r6L  = $1C
r6H  = $1D
r7L  = $1E
r7H  = $1F
r8L  = $20
r8H  = $21
r9L  = $22
r9H  = $23
r10L = $24
r10H = $25
r11L = $26
r11H = $27
r12L = $28
r12H = $29
r13L = $2A
r13H = $2B
r14L = $2C
r14H = $2D
r15L = $2E
r15H = $2F

; Zero-Page Temporary Pointers
ZP_PTR_1 = $7E
ZP_PTR_2 = $30
ZP_PTR_3 = $32
ZP_PTR_4 = $34

; F256 MicroKernel
;
; Kernel Functions
KERNEL_FN_FILE_CLOSE = $FF68
KERNEL_FN_FILE_OPEN  = $FF5C
KERNEL_FN_FILE_READ  = $FF60
KERNEL_FN_FILE_WRITE = $FF64
KERNEL_FN_READ_DATA  = $FF04
KERNEL_FN_NEXT_EVENT = $FF00
KERNEL_FN_YIELD      = $FF0C
; Kernel Registers
KERNEL_REG_DMA_CTRL           = $DF00
KERNEL_REG_DMA_FILL_VAL       = $DF01
KERNEL_REG_DMA_STATUS         = $DF01
KERNEL_REG_DMA_SRC_ADDR       = $DF04 ; 19 bits
KERNEL_REG_DMA_DST_ADDR       = $DF08 ; 19 bits
KERNEL_REG_DMA_1D_COPY_COUNT  = $DF0C ; 19 bits
KERNEL_REG_DMA_2D_COPY_WIDTH  = $DF0C ; 16 bits
KERNEL_REG_DMA_2D_COPY_HEIGHT = $DF0E ; 16 bits
KERNEL_REG_DMA_2D_SRC_STRIDE  = $DF10 ; 16 bits
KERNEL_REG_DMA_2D_DST_STRIDE  = $DF12 ; 16 bits
KERNEL_REG_TIMER0_CTR         = $D650 ; 8 bits
KERNEL_REG_TIMER0_VALUE       = $D651 ; 24 bits
KERNEL_REG_TIMER1_CTR         = $D658 ; 8 bits
KERNEL_REG_TIMER1_STAT        = $D658 ; 8 bits
KERNEL_REG_TIMER1_VALUE       = $D659 ; 24 bits
KERNEL_REG_TIMER1_CMP_CTR     = $D65C ; 8 bits
KERNEL_REG_TIMER1_CMP         = $D65D ; 24 bits

; Kernel Function Arguments
KERNEL_ARGS_EVENTS              = $F0
KERNEL_ARGS_FILE_CLOSE_STREAM   = $F3
KERNEL_ARGS_FILE_OPEN_FNAME     = $FB
KERNEL_ARGS_FILE_OPEN_FNAME_LEN = $FD
KERNEL_ARGS_FILE_OPEN_DRIVE     = $F3
KERNEL_ARGS_FILE_OPEN_COOKIE    = $F4
KERNEL_ARGS_FILE_OPEN_MODE      = $F5
KERNEL_ARGS_FILE_READ_STREAM    = $F3
KERNEL_ARGS_FILE_READ_BUFLEN    = $F4
KERNEL_ARGS_READ_DATA_BUF       = $FB
KERNEL_ARGS_READ_DATA_BUFLEN    = $FD
KERNEL_ARGS_FILE_WRITE_STREAM   = $F3
KERNEL_ARGS_FILE_WRITE_BUF      = $FB
KERNEL_ARGS_FILE_WRITE_BUFLEN   = $FD

; Kernel Function Defines
KERNEL_DMA_CTRL__START    = $80
KERNEL_DMA_CTRL__INT_EN   = $08
KERNEL_DMA_CTRL__FILL     = $04
KERNEL_DMA_CTRL__2D       = $02
KERNEL_DMA_CTRL__ENABLE   = $01
KERNEL_DMA_STATUS__BUSY   = $80
KERNEL_EVENT_FILE__CLOSED = $32
KERNEL_EVENT_FILE__OPENED = $2A
KERNEL_EVENT_FILE__DATA   = $2C
KERNEL_EVENT_FILE__WROTE  = $2E
KERNEL_EVENT_FILE__ERROR  = $38
KERNEL_EVENT_FILE__EOF    = $30
KERNEL_EVENT_KEY__PRESSED = $08
KERNEL_FILE_OPEN_DRIVE__SD_CARD = $00
KERNEL_FILE_OPEN_DRIVE__IEC_8   = $01
KERNEL_FILE_OPEN_DRIVE__IEC_9   = $02
KERNEL_TIMER__INT_EN = $80 ; don't know what this flag is for
KERNEL_TIMER__UP     = $08
KERNEL_TIMER__LOAD   = $04
KERNEL_TIMER__CLEAR  = $02
KERNEL_TIMER__ENABLE = $01

; Vintage Addresses
VINTAGE_HAS_ERROR  = $D7
VINTAGE_NEXT_EVENT = $D8
VINTAGE_TEMP_A     = $E9
VINTAGE_TEMP_X     = $EA
VINTAGE_TEMP_Y     = $EB
;
VINTAGE_IO_TARGET      = $E6 ; 0 = stdout/stdin; 1 = file
VINTAGE_IO_STREAM      = $E7 ; if reading/writing a file; this is the stream #
VINTAGE_IO_NEXT_CHAR   = $E8 ; if writing to a file; this contains the next char
VINTAGE_IN_PENDING_BYTE = $E2 ; readchar look-ahead: the peeked byte
VINTAGE_IN_PENDING      = $E3 ; readchar look-ahead: 1 = byte is valid
VINTAGE_IN_STREAM       = $E4 ; stream # of the current input file
VINTAGE_TEXTLAYER_LINE = $EC
VINTAGE_TEXTLAYER_ROW  = $EE
VINTAGE_TEXTLAYER_COL  = $EF

; Vintage Defines
VINTAGE_IO_TARGET__STDOUT = $00
VINTAGE_IO_TARGET__STDIN  = $00
VINTAGE_IO_TARGET__FILE   = $01

; F256K Video (Tiny Vicky)
F256K_IOREG      = $0001 ; IO page select (bits 0-1); bit 2 = IO disable
F256K_MCR        = $D000 ; mode control (IO page 0 offset $1000)
F256K_MCR__GAMMA = $40   ; MCR bit 6: gamma correction enable
F256K_BRD_COL    = $D005 ; border color: +0 blue, +1 green, +2 red
F256K_FG_PAL     = $D800 ; text foreground palette: 16 x (blue, green, red, -)
F256K_BG_PAL     = $D840 ; text background palette: 16 x (blue, green, red, -)

.org $0300
.segment "STARTUP"
.segment "INIT"
.segment "ONCE"
.segment "CODE"

   jmp fn_main


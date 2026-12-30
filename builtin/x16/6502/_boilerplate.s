;[BUILTIN-BLOCK-START]
;========================================================;
; Commander X16 Platform Includes                        ;
;--------------------------------------------------------;
; Based on information from the following git repo:      ;
;                                                        ;
;     https://github.com/X16Community/x16-docs/          ;
;                                                        ;
; Specifically for Release 49 ("Pyrite")                 ;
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
; RAM/ROM Banks                                          ;
;--------------------------------------------------------;
BANK_NO_RAM = $0
BANK_NO_ROM = $1

;--------------------------------------------------------;
; X16 KERNAL API                                         ;
;--------------------------------------------------------;
ACPTR  = $FFA5
BASIN  = $FFCF
BSAVE  = $FEBA
BSOUT  = $FFD2
CINT   = $FF81
CIOUT  = $FFA8
CLALL  = $FFE7
CLOSE  = $FFC3
CHKIN  = $FFC6
CHKOUT = $FFC9
clock_get_date_time = $FF50
clock_set_date_time = $FF4D
CHRIN = $FFCF
CHROUT = $FFD2
CLOSE_ALL = $FF4A
CLRCHN = $FFCC
console_init = $FEDB
console_get_char = $FEE1
console_put_char = $FEDE
console_put_image = $FED8
console_set_paging_message = $FED5
enter_basic = $FF47
entropy_get = $FECF
extapi = $FEAB
extapi16 = $FEA8
fetch = $FF74
FB_cursor_next_line = $FF02
FB_cursor_position = $FEFF
FB_fill_pixels = $FF17
FB_filter_pixels = $FF1A
FB_get_info = $FEF9
FB_get_pixel = $FF05
FB_get_pixels = $FF08
FB_init = $FEF6
FB_move_pixels = $FF1D
FB_set_8_pixels = $FF11
FB_set_8_pixels_opaque = $FF14
FB_set_palette = $FEFC
FB_set_pixel = $FF0B
FB_set_pixels = $FF0E
GETIN = $FFE4
GRAPH_clear = $FF23
GRAPH_draw_image = $FF38
GRAPH_draw_line = $FF2C
GRAPH_draw_oval = $FF35
GRAPH_draw_rect = $FF2F
GRAPH_get_char_size = $FF3E
GRAPH_init = $FF20
GRAPH_move_rect = $FF32
GRAPH_put_char = $FF41
GRAPH_set_colors = $FF29
GRAPH_set_font = $FF3B
GRAPH_set_window = $FF26
i2c_batch_read = $FEB4
i2c_batch_write = $FEB7
i2c_read_byte = $FEC6
i2c_write_byte = $FEC9
IOBASE = $FFF3
IOINIT = $FF84
JSRFAR = $FF6E
joystick_get = $FF56
joystick_scan = $FF53
kbd_scan = $FF9F
kbdbuf_get_modifiers = $FEC0
kbdbuf_peek = $FEBD
kbdbuf_put = $FEC3
keymap = $FED2
LISTEN = $FFB1
LKUPLA = $FF59
LKUPSA = $FF5C
LOAD = $FFD5
MACPTR = $FF44
MCIOUT = $FEB1
MEMBOT = $FF9C
MEMTOP = $FF99
memory_copy = $FEE7
MEMORY_COPY = $FEE7
memory_crc = $FEEA
memory_decompress = $FEED
memory_fill = $FEE4
monitor = $FECC
mouse_config = $FF68
mouse_get = $FF6B
mouse_scan = $FF71
OPEN = $FFC0
PLOT = $FFF0
PRIMM = $FF7D
RDTIM = $FFDE
READST = $FFB7
SAVE = $FFD8
SCNKEY = $FF9F
SCREEN = $FFED
screen_mode = $FF5F
screen_set_charset = $FF62
SECOND = $FF93
SETLFS = $FFBA
SETMSG = $FF90
SETNAM = $FFBD
SETTIM = $FFDB
SETTMO = $FFA2
sprite_set_image = $FEF0
sprite_set_position = $FEF3
stash = $FF77
STOP = $FFE1
TALK = $FFB4
TKSA = $FF96
UDTIM = $FFEA
UNLSN = $FFAE
UNTLK = $FFAB

;--------------------------------------------------------;
; VERA Registers                                         ;
;--------------------------------------------------------;
VERA_ADDR       = $9F20
VERA_ADDR_L     = $9F20
VERA_ADDR_M     = $9F21
VERA_ADDR_H     = $9F22
VERA_DATA0      = $9F23
VERA_DATA1      = $9F24
VERA_CTRL       = $9F25
VERA_IEN        = $9F26
VERA_ISR        = $9F27
VERA_IRQLINE_L  = $9F28
VERA_SCANLINE_L = $9F28

VERA_DC_VIDEO  = $9F29
VERA_DC_HSCALE = $9F2A
VERA_DC_VSCALE = $9F2B
VERA_DC_BORDER = $9F2C

VERA_DC_HSTART = $9F29
VERA_DC_HSTOP  = $9F2A
VERA_DC_VSTART = $9F2B
VERA_DC_VSTOP  = $9F2C

VERA_FX_CTRL     = $9F29
VERA_FX_TILEBASE = $9F2A
VERA_FX_MAPBASE  = $9F2B
VERA_FX_MULT     = $9F2C

VERA_FX_X_INCR_L = $9F29
VERA_FX_X_INCR_H = $9F2A
VERA_FX_Y_INCR_L = $9F2B
VERA_FX_Y_INCR_H = $9F2C

VERA_FX_X_POS_L = $9F29
VERA_FX_X_POS_H = $9F2A
VERA_FX_Y_POS_L = $9F2B
VERA_FX_Y_POS_H = $9F2C

VERA_FX_X_POS_S     = $9F29
VERA_FX_Y_POS_S     = $9F2A
VERA_FX_POLY_FILL_L = $9F2B
VERA_FX_POLY_FILL_H = $9F2C

VERA_FX_CACHE_L     = $9F29
VERA_FX_ACCUM_RESET = $9F29
VERA_FX_CACHE_M     = $9F2A
VERA_FX_ACCUM       = $9F2A
VERA_FX_CACHE_H     = $9F2B
VERA_FX_CACHE_U     = $9F2C

VERA_DC_VER0 = $9F29
VERA_DC_VER1 = $9F2A
VERA_DC_VER2 = $9F2B
VERA_DC_VER3 = $9F2C

VERA_L0_CONFIG    = $9F2D
VERA_L0_MAPBASE   = $9F2E
VERA_L0_TILEBASE  = $9F2F
VERA_L0_HSCROLL_L = $9F30
VERA_L0_HSCROLL_H = $9F31
VERA_L0_VSCROLL_L = $9F32
VERA_L0_VSCROLL_H = $9F33
VERA_L1_CONFIG    = $9F34
VERA_L1_MAPBASE   = $9F35
VERA_L1_TILEBASE  = $9F36
VERA_L1_HSCROLL_L = $9F37
VERA_L1_HSCROLL_H = $9F38
VERA_L1_VSCROLL_L = $9F39
VERA_L1_VSCROLL_H = $9F3A
VERA_AUDIO_CTRL   = $9F3B
VERA_AUDIO_RATE   = $9F3C
VERA_AUDIO_DATA   = $9F3D
VERA_SPI_DATA     = $9F3E
VERA_SPI_CTRL     = $9F3F

;--------------------------------------------------------;
; Start of Code                                          ;
;--------------------------------------------------------;
.org $080D
.segment "STARTUP"
.segment "INIT"
.segment "ONCE"
.segment "CODE"

   jmp fn_main

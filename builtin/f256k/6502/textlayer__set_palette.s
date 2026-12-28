;[BUILTIN-BLOCK-START]
_textlayer__set_palette:
   ;-----------------------------------------------------;
   ; Programs the F256K text layer color palette to give ;
   ; compiled programs the classic SuperBASIC look:      ;
   ;   background  = blue          (#0000AA)             ;
   ;   foreground  = light warm grey (#AAAA8A)           ;
   ;                                                      ;
   ; The per-cell color LUT refers to foreground palette ;
   ; index 1 and background palette index 2, i.e. the    ;
   ; color byte $12 (see textlayer__clear / newline).    ;
   ;-----------------------------------------------------;
   ; Save the IO page select register and switch to IO page 0
   lda F256K_IOREG
   pha
   and #$F8            ; page select = 0 (IO page 0); clear IO-disable
   sta F256K_IOREG
   ;
   ; Disable gamma correction so the palette bytes below are
   ; interpreted as direct RGB values
   lda F256K_MCR
   and #$BF            ; clear bit 6 (gamma enable); keep all other bits
   sta F256K_MCR
   ;
   ; Foreground palette entry 1 = light warm grey (#AAAA8A)
   ; each palette entry is laid out: +0 blue, +1 green, +2 red
   lda #$8A            ; blue
   sta F256K_FG_PAL + 4 + 0
   lda #$AA            ; green
   sta F256K_FG_PAL + 4 + 1
   lda #$AA            ; red
   sta F256K_FG_PAL + 4 + 2
   ;
   ; Background palette entry 2 = blue (#0000AA)
   lda #$AA            ; blue
   sta F256K_BG_PAL + 8 + 0
   lda #$00            ; green
   sta F256K_BG_PAL + 8 + 1
   lda #$00            ; red
   sta F256K_BG_PAL + 8 + 2
   ;
   ; Border color = blue (#0000AA) to match the background
   lda #$AA            ; blue
   sta F256K_BRD_COL + 0
   lda #$00            ; green
   sta F256K_BRD_COL + 1
   lda #$00            ; red
   sta F256K_BRD_COL + 2
   ;
   ; Restore the IO page select register
   pla
   sta F256K_IOREG
   rts
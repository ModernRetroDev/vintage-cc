;REQUIRES  eval_gteq__u24
;REQUIRES  minus_equals__u24_u24
;
;[BUILTIN-BLOCK-START]
_div_by_10__u24:
   ;-----------------------------------------------------;
   ; r0-r0+2 = NUMBER TO BE DIVIDED BY 10                ;
   ;-----------------------------------------------------;
   ; Clobbers ??? X, Y, r0-r4L, ZP_PTR_1, ZP_PTR_2       ;
   ;-----------------------------------------------------;
   ; val  @ r0-r0+2: working copy of V                   ;
   ; tens @ r1H-r1H+2: 10's multiple                     ;
   ; res  @ r3-r3+2: result of V/10.                     ;
   ;-----------------------------------------------------;
   ; Result is stored within `r0-r0+2` as it came in.    ;
   ;-----------------------------------------------------;

   ldy #0 ; Y = iteration ctr
   ; r1 = result; starts as a zero
   lda #0
   sta r3   ; res_L
   sta r3+1 ; res_M
   sta r3+2 ; res_H

   ; load 10 << 4; store in tens_H
   lda #0
   sta r1H   ; tens_L
   sta r1H+1 ; tens_M
   lda #160
   sta r1H+2 ; tens_H

   ; set ZP_PTR_1 to `val` (r0)
   lda #<r0
   sta ZP_PTR_1
   lda #>r0
   sta ZP_PTR_1+1

   ; set ZP_PTR_2 to `tens` (r1H)
   lda #<r1H
   sta ZP_PTR_2
   lda #>r1H
   sta ZP_PTR_2+1

_div_by_10__u24__loop__check:
   ; check if iteration ctr is zero
   tya
   cmp #21
   bne _div_by_10__u24__loop
   ; else: the loop is now over; move result into r0
   lda r3   ; res_L
   sta r0   ; val_L
   lda r3+1 ; res_M
   sta r0+1 ; val_M
   lda r3+2 ; res_H
   sta r0+2 ; val_H
   rts

_div_by_10__u24__loop:
   ; shift result value
   asl r3   ; res_L
   rol r3+1 ; res_M
   rol r3+2 ; res_H

   ; store Y into X before calling `eval_gteq` or `minus_equals`
   tya
   tax
   ; check if value >= tens
   jsr _eval_gteq__u24 ; compares ZP_PTR_1 to ZP_PTR_2; 0/1 in A
   cmp #1

   beq _div_by_10__u24__loop__gteq
   bra _div_by_10__u24__loop__shift_inc

_div_by_10__u24__loop__gteq:
   ; subtract 10's multiple from remainder
   jsr _minus_equals__u24_u24 ; subtracts ZP_PTR_2 from ZP_PTR_1; clobbers Y
   ; add to the result
   lda r3 ; res_L
   ora #%00000001
   sta r3 ; res_L

_div_by_10__u24__loop__shift_inc:
   ; shift `tens` value down
   lda r1H+2 ; tens_H
   clc
   ror
   sta r1H+2 ; tens_H
   lda r1H+1 ; tens_M
   ror
   sta r1H+1 ; tens_M
   lda r1H   ; tens_L
   ror
   sta r1H   ; tens_L
   ; restore Y from X
   txa
   tay
   ;
   iny
   bra _div_by_10__u24__loop__check

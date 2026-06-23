;REQUIRES  eval_gteq__u16
;REQUIRES  minus_equals__u16_u16
;
;[BUILTIN-BLOCK-START]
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

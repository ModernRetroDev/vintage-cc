;REQUIRES  eval_lteq__u24
;
;[BUILTIN-BLOCK-START]
_eval_gt__u24:
   ;-----------------------------------------------------;
   ; ZP_PTR_1 = POINTS TO VALUE ONE.                     ;
   ; ZP_PTR_2 = POINTS TO VALUE TWO.                     ;
   ;-----------------------------------------------------;
   jsr _eval_lteq__u24
   ; flip the value returned by `<=`
   eor #1
   rts

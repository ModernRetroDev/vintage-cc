;REQUIRES  eval_lt__i8
;
;[BUILTIN-BLOCK-START]
_eval_gteq__i8:
   ;-----------------------------------------------------;
   ; Calculates v0 >= v1                                 ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, r0                                   ;
   ;-----------------------------------------------------;
   ; v0 (A) = First value.                               ;
   ; v1 (X) = Second value.                              ;
   ;-----------------------------------------------------;
   jsr _eval_lt__i8
   ; flip the value returned by `<`
   eor #1
   rts

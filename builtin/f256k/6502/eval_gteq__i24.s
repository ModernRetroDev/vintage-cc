;REQUIRES  eval_lt__i24
;
;[BUILTIN-BLOCK-START]
_eval_gteq__i24:
   ;-----------------------------------------------------;
   ; Calculates v0 >= v1                                 ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, r0, r1, r2                           ;
   ;-----------------------------------------------------;
   ; v0  (r0L-r1L) = First value.                        ;
   ; v1  (r1H-r2H) = Second value.                       ;
   ; msb (r3)     = Sign bit of v0.                      ;
   ;-----------------------------------------------------;
   jsr _eval_lt__i24
   ; flip the value returned by `<`
   eor #1
   rts

;REQUIRES  eval_lt__i16
;
;[BUILTIN-BLOCK-START]
_eval_gteq__i16:
   ;-----------------------------------------------------;
   ; Calculates v0 >= v1                                 ;
   ;-----------------------------------------------------;
   ; Clobbers A, X, r0, r1, r2                           ;
   ;-----------------------------------------------------;
   ; v0  (r0) = First value.                             ;
   ; v1  (r1) = Second value.                            ;
   ; msb (r2) = Sign bit of v0.                          ;
   ;-----------------------------------------------------;
   jsr _eval_lt__i16
   ; flip the value returned by `<`
   eor #1
   rts

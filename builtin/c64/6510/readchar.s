;[BUILTIN-BLOCK-START]
_readchar:
   ;-----------------------------------------------------;
   ; Read a char from STDIN.                             ;
   ;-----------------------------------------------------;
   jsr CHRIN
   tax
   ; X - now contains the character read
   jsr READST
   and #$40
   ; A - now contains EOT status
   rts

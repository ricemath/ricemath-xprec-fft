>>SOURCE FORMAT FREE
*> Test helper: reads a comma list of 16-digit hex numbers (the bits of
*> doubles, high digit first) into a table of COMP-2, and counts them.
IDENTIFICATION DIVISION.
PROGRAM-ID. HEXLIST.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  POS            BINARY-LONG.
01  IDX            BINARY-LONG.
01  HI-N           BINARY-LONG.
01  LO-N           BINARY-LONG.
01  HEX-CH             PIC X.
01  BUF.
    05  BYTE-OF    PIC X OCCURS 8 TIMES.
LINKAGE SECTION.
01  TXT            PIC X(8192).
01  TBL.
    05  ITEM       COMP-2 OCCURS 200 TIMES.
01  CNT            BINARY-LONG.
PROCEDURE DIVISION USING TXT TBL CNT.
MAIN-PARA.
    MOVE 0 TO CNT
    MOVE 1 TO POS
    PERFORM UNTIL POS > 8000 OR TXT(POS:1) = SPACE
        IF TXT(POS:1) = ","
            ADD 1 TO POS
        END-IF
        ADD 1 TO CNT
        PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 8
            MOVE TXT(POS:1) TO HEX-CH
            PERFORM NIBBLE
            MOVE HI-N TO LO-N
            MOVE TXT(POS + 1:1) TO HEX-CH
            PERFORM NIBBLE
            MOVE FUNCTION CHAR(LO-N * 16 + HI-N + 1) TO BYTE-OF(9 - IDX)
            ADD 2 TO POS
        END-PERFORM
        MOVE BUF TO TBL(8 * (CNT - 1) + 1:8)
    END-PERFORM
    GOBACK.
NIBBLE.
    IF HEX-CH >= "a"
        COMPUTE HI-N = FUNCTION ORD(HEX-CH) - 88
    ELSE
        COMPUTE HI-N = FUNCTION ORD(HEX-CH) - 49
    END-IF.
END PROGRAM HEXLIST.

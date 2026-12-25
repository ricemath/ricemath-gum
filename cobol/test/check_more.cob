      *> Tests of the COBOL binding for the multivariate, validation and region functions.
      *> Arguments: tests/data/multivariate.tsv, gum_validation.tsv, mc_multivariate.tsv.
      *> Each row is replayed through CALL at the bound of the Rust test. The program ends
      *> with return code 1 on a fault.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECKMORE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION LINE SEQUENTIAL FILE STATUS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD  CASES.
       01  CASE-LINE                   PIC X(30000).
       WORKING-STORAGE SECTION.
       COPY "ricemath_gum.cpy".
       01  WS-PATH                     PIC X(512).
       01  WS-FS                       PIC XX.
       01  WS-TAB                      PIC X VALUE X"09".
       01  FAILURES                    BINARY-LONG VALUE 0.
       01  N-ROWS                      BINARY-LONG VALUE 0.
       01  N-ERRORS                    BINARY-LONG VALUE 0.
       01  N-MV-ERR                    BINARY-LONG VALUE 0.
       01  N-GV-ROWS                   BINARY-LONG VALUE 0.
       01  N-GV-ERR                    BINARY-LONG VALUE 0.
       01  N-MC                        BINARY-LONG VALUE 0.
       01  N-SENS                      BINARY-LONG VALUE 0.
       01  MODEL-PTR                   USAGE POINTER.
       01  NULL-PTR                    USAGE POINTER VALUE NULL.
       01  SEG-POS                     BINARY-LONG.
       01  SEG-TXT                     PIC X(16).
       01  F1                          PIC X(64).
       01  F2                          PIC X(64).
       01  F3                          PIC X(30000).
       01  F4                          PIC X(200).
       01  F5                          PIC X(200).
       01  F6                          PIC X(200).
       01  F7                          PIC X(200).
       01  F8                          PIC X(200).
       01  G-F2                        PIC X(30000).
       01  G-F3                        PIC X(30000).
       01  G-F4                        PIC X(30000).
       01  G-F5                        PIC X(30000).
       01  G-F6                        PIC X(30000).
       01  G-F7                        PIC X(30000).
       01  G-F8                        PIC X(30000).
       01  G-F9                        PIC X(30000).
       01  G-F10                       PIC X(30000).
       01  G-F11                       PIC X(30000).
       01  G-F12                       PIC X(30000).
       01  P-F                         PIC X(30000) OCCURS 12.
       01  ARGS                        COMP-2 OCCURS 4000.
       01  VALS                        COMP-2 OCCURS 4000.
       01  EST                         COMP-2 OCCURS 200.
       01  COV                         COMP-2 OCCURS 4000.
       01  SEST                        COMP-2 OCCURS 200.
       01  SCOV                        COMP-2 OCCURS 4000.
       01  PS                          COMP-2 OCCURS 200.
       01  WORK-T                      COMP-2 OCCURS 20000.
       01  GOTS                        COMP-2 OCCURS 4400.
       01  WANTS                       COMP-2 OCCURS 4400.
       01  SCALES                      COMP-2 OCCURS 4400.
       01  OUT4                        COMP-2 OCCURS 4.
       01  OUTM                        COMP-2 OCCURS 400.
       01  NARGS                       BINARY-LONG.
       01  NV                          BINARY-LONG.
       01  NE                          BINARY-LONG.
       01  NC                          BINARY-LONG.
       01  NP                          BINARY-LONG.
       01  NW                          BINARY-LONG.
       01  NS                          BINARY-LONG.
       01  NG                          BINARY-LONG.
       01  NCASE                       BINARY-LONG.
       01  CASE-NO                     BINARY-LONG.
       01  MAXN                        BINARY-LONG VALUE 4000.
       01  MAXBIG                      BINARY-LONG VALUE 4400.
       01  SEGSIZE                     BINARY-LONG VALUE 30000.
       01  I                           BINARY-LONG.
       01  J                           BINARY-LONG.
       01  N                           BINARY-LONG.
       01  M-DIM                       BINARY-LONG.
       01  ENTRY-IX                    BINARY-LONG.
       01  L1                          BINARY-DOUBLE UNSIGNED.
       01  L2                          BINARY-DOUBLE UNSIGNED.
       01  L3                          BINARY-DOUBLE UNSIGNED.
       01  L4                          BINARY-DOUBLE UNSIGNED.
       01  L5                          BINARY-DOUBLE UNSIGNED.
       01  M-SZ                        BINARY-DOUBLE UNSIGNED.
       01  P2                          BINARY-LONG.
       01  P3                          BINARY-LONG.
       01  STATUS-CODE                 BINARY-LONG.
       01  KIND                        BINARY-LONG.
       01  WANT-KIND                   BINARY-LONG.
       01  OK                          BINARY-LONG.
       01  U32-OUT                     BINARY-LONG UNSIGNED.
       01  DIGITS                      BINARY-LONG UNSIGNED.
       01  K-V                         COMP-2.
       01  K-X                         COMP-2 VALUE 4503599627.370496.
       01  SCALE-V                     COMP-2.
       01  WANT-V                      COMP-2.
       01  ERR-FIELD                   PIC X(32).
       01  ERR-WANT                    PIC X(64).
       01  ERR-TEXT                    PIC X(64).
       01  FIELD-NAME                  PIC X(16).
       01  LABEL-TEXT                  PIC X(120).
       01  W-NAME                      PIC X(64).
       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           PERFORM REPLAY-MULTIVARIATE
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           PERFORM REPLAY-VALIDATION
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           PERFORM REPLAY-MC
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           PERFORM REPLAY-SENS
           IF N-SENS < 50
               MOVE "too few sensitivity rows" TO LABEL-TEXT
               PERFORM FAIL-PARA
           END-IF
           IF N-MV-ERR NOT = 8 OR N-GV-ERR NOT = 8 OR N-GV-ROWS NOT = 64
               OR N-MC NOT = 39
               MOVE "row counts differ from Rust" TO LABEL-TEXT
               PERFORM FAIL-PARA
           END-IF
           DISPLAY "cobol more: " N-ROWS " value rows, " N-ERRORS
               " error rows, " N-MC " region cases"
           IF FAILURES > 0
               DISPLAY "FAILED: " FAILURES " check(s)"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "cobol more: all checks passed"
           MOVE 0 TO RETURN-CODE
           STOP RUN.

       FAIL-PARA.
           ADD 1 TO FAILURES
           IF FAILURES <= 20
               DISPLAY "FAIL: " FUNCTION TRIM(LABEL-TEXT)
           END-IF.

       OPEN-CASES.
           OPEN INPUT CASES
           IF WS-FS NOT = "00"
               MOVE "cannot open a fixture file" TO LABEL-TEXT
               PERFORM FAIL-PARA
           END-IF.

      *> Compare the error of the last call with the error text ERR-WANT:
      *> "-" (no error), "NoValue", "InvalidInput:name" or a bare name.
       CHECK-ERROR.
           MOVE SPACES TO ERR-FIELD
           UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO ERR-FIELD
           IF ERR-WANT(1:7) = "NoValue"
               MOVE RM-GUM-NO-VALUE TO WANT-KIND
           ELSE
               MOVE RM-GUM-INVALID-INPUT TO WANT-KIND
           END-IF
           IF STATUS-CODE = 0
               STRING FUNCTION TRIM(W-NAME) ": expected error "
                   FUNCTION TRIM(ERR-WANT) DELIMITED BY SIZE
                   INTO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           CALL STATIC "rm_gum_error_kind" USING BY VALUE STATUS-CODE
               RETURNING KIND
           IF KIND NOT = WANT-KIND
               STRING FUNCTION TRIM(W-NAME) ": wrong error kind for "
                   FUNCTION TRIM(ERR-WANT) DELIMITED BY SIZE
                   INTO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           IF WANT-KIND = RM-GUM-INVALID-INPUT
               IF ERR-WANT(1:13) = "InvalidInput:"
                   MOVE ERR-WANT(14:) TO ERR-TEXT
               ELSE
                   MOVE ERR-WANT TO ERR-TEXT
               END-IF
               IF ERR-FIELD NOT = ERR-TEXT
                   STRING FUNCTION TRIM(W-NAME) ": wrong argument name "
                       FUNCTION TRIM(ERR-FIELD) DELIMITED BY SIZE
                       INTO LABEL-TEXT
                   PERFORM FAIL-PARA
               END-IF
           END-IF.

      *> GOTS(I), WANTS(I), SCALES(I) for I = 1 .. NW, bound K-V (times 2^-52 times scale).
       COMPARE-LIST.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
               CALL STATIC "rmcob_close" USING GOTS(I) WANTS(I) K-V
                   SCALES(I) OK
               IF OK = 0
                   STRING FUNCTION TRIM(W-NAME)
                       ": value differs from the fixture"
                       DELIMITED BY SIZE INTO LABEL-TEXT
                   PERFORM FAIL-PARA
               END-IF
           END-PERFORM.

      *> ---- multivariate.tsv: output_covariance and output_correlation ----
       REPLAY-MULTIVARIATE.
           PERFORM OPEN-CASES
           PERFORM UNTIL 1 = 0
               READ CASES AT END EXIT PERFORM END-READ
               IF CASE-LINE(1:1) NOT = "#" AND NOT = SPACE
                   MOVE SPACES TO F1 F2 F3 F4 F5 F6 F7 F8
                   UNSTRING CASE-LINE DELIMITED BY WS-TAB INTO
                       F1 F2 F3 F4 F5 F6 F7 F8
                   PERFORM MULTIVARIATE-ROW
               END-IF
           END-PERFORM
           CLOSE CASES.

       MULTIVARIATE-ROW.
           MOVE F1 TO W-NAME
           COMPUTE N = FUNCTION NUMVAL(F2)
           CALL STATIC "rmcob_parse_list" USING F3 ARGS(1)
               BY VALUE MAXN BY REFERENCE NARGS
           MOVE ARGS(1) TO ENTRY-IX
           MOVE ARGS(2) TO M-DIM
           MOVE ARGS(2) TO M-SZ
           COMPUTE L5 = M-DIM * M-DIM
           MOVE 0 TO RM-DETAIL-SET
           MOVE -1 TO STATUS-CODE
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 400
               MOVE 0 TO OUTM(I)
           END-PERFORM
           IF F1(1:17) = "output_covariance"
               MOVE N TO L1
               COMPUTE L3 = NARGS - 2 - N
               COMPUTE P3 = N + 3
               CALL STATIC "rm_gum_output_covariance" USING
                   BY REFERENCE ARGS(3) BY VALUE L1 M-SZ
                   BY REFERENCE ARGS(P3) BY VALUE L3
                   BY REFERENCE OUTM(1) BY VALUE L5
                   BY REFERENCE U32-OUT RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
           ELSE
               COMPUTE L1 = NARGS - 2
               CALL STATIC "rm_gum_output_correlation" USING
                   BY REFERENCE ARGS(3) BY VALUE L1 M-SZ
                   BY REFERENCE OUTM(1) BY VALUE L5
                   BY REFERENCE U32-OUT RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
           END-IF
           ADD 1 TO N-ROWS
           IF F4(1:1) NOT = "-"
               ADD 1 TO N-ERRORS
               ADD 1 TO N-MV-ERR
               MOVE F4 TO ERR-WANT
               PERFORM CHECK-ERROR
               EXIT PARAGRAPH
           END-IF
           IF STATUS-CODE NOT = 0
               STRING FUNCTION TRIM(F1) ": unexpected error status"
                   DELIMITED BY SIZE INTO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           COMPUTE I = ENTRY-IX + 1
           MOVE OUTM(I) TO GOTS(1)
           CALL STATIC "rmcob_parse_list" USING F5 WANTS(1)
               BY VALUE 1 BY REFERENCE NW
           CALL STATIC "rmcob_parse_list" USING F6 SCALES(1)
               BY VALUE 1 BY REFERENCE NW
           CALL STATIC "rmcob_parse_list" USING F7 K-V
               BY VALUE 1 BY REFERENCE NW
           MOVE 1 TO NW
           MOVE F1 TO W-NAME
           PERFORM COMPARE-LIST
           CALL STATIC "rmcob_parse_list" USING F8 WANTS(1)
               BY VALUE 1 BY REFERENCE NW
           MOVE K-X TO K-V
           MOVE 1 TO NW
           PERFORM COMPARE-LIST.

      *> ---- gum_validation.tsv ----
       REPLAY-VALIDATION.
           PERFORM OPEN-CASES
           PERFORM UNTIL 1 = 0
               READ CASES AT END EXIT PERFORM END-READ
               IF CASE-LINE(1:1) NOT = "#" AND NOT = SPACE
                   MOVE SPACES TO F1 F2 F3 F4 F5 F6 F7 F8
                   UNSTRING CASE-LINE DELIMITED BY WS-TAB INTO
                       F1 F2 F3 F4 F5 F6 F7 F8
                   PERFORM VALIDATION-ROW
               END-IF
           END-PERFORM
           CLOSE CASES.

       VALIDATION-ROW.
           MOVE F1 TO W-NAME
           CALL STATIC "rmcob_parse_list" USING F3 ARGS(1)
               BY VALUE MAXN BY REFERENCE NARGS
           MOVE ARGS(6) TO DIGITS
           MOVE 0 TO RM-DETAIL-SET
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
               MOVE 0 TO OUT4(I)
           END-PERFORM
           CALL STATIC "rm_gum_gum_validation" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4) ARGS(5) DIGITS
               BY REFERENCE OUT4(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           IF F4(1:1) NOT = "-"
               ADD 1 TO N-ERRORS
               ADD 1 TO N-GV-ERR
               MOVE F4 TO ERR-WANT
               PERFORM CHECK-ERROR
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO N-ROWS
           ADD 1 TO N-GV-ROWS
           IF STATUS-CODE NOT = 0
               STRING FUNCTION TRIM(F1) " " FUNCTION TRIM(F2)
                   ": unexpected error status" DELIMITED BY SIZE
                   INTO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           EVALUATE FUNCTION TRIM(F2)
               WHEN "d_low"   MOVE OUT4(1) TO GOTS(1)
               WHEN "d_high"  MOVE OUT4(2) TO GOTS(1)
               WHEN "delta"   MOVE OUT4(3) TO GOTS(1)
               WHEN OTHER     MOVE OUT4(4) TO GOTS(1)
           END-EVALUATE
           CALL STATIC "rmcob_parse_list" USING F5 WANTS(1)
               BY VALUE 1 BY REFERENCE NW
           CALL STATIC "rmcob_parse_list" USING F6 SCALES(1)
               BY VALUE 1 BY REFERENCE NW
           CALL STATIC "rmcob_parse_list" USING F7 K-V
               BY VALUE 1 BY REFERENCE NW
           MOVE 1 TO NW
           STRING FUNCTION TRIM(F1) " " FUNCTION TRIM(F2)
               DELIMITED BY SIZE INTO W-NAME
           PERFORM COMPARE-LIST
           CALL STATIC "rmcob_parse_list" USING F8 WANTS(1)
               BY VALUE 1 BY REFERENCE NW
           MOVE 1 TO NW
           PERFORM COMPARE-LIST.

      *> ---- mc_multivariate.tsv ----
       REPLAY-MC.
           PERFORM OPEN-CASES
           PERFORM UNTIL 1 = 0
               READ CASES AT END EXIT PERFORM END-READ
               IF CASE-LINE(1:2) = "mc"
                   MOVE SPACES TO F1 G-F2 G-F3 G-F4 G-F5 G-F6 G-F7 G-F8
                       G-F9 G-F10 G-F11 G-F12
                   UNSTRING CASE-LINE DELIMITED BY WS-TAB INTO
                       F1 G-F2 G-F3 G-F4 G-F5 G-F6 G-F7 G-F8 G-F9
                       G-F10 G-F11 G-F12
                   PERFORM MC-ROW
               END-IF
           END-PERFORM
           CLOSE CASES.

       MC-ROW.
           MOVE F1 TO W-NAME
           CALL STATIC "rmcob_pick" USING G-F2
               BY VALUE 1 BY REFERENCE P-F(1)
               BY VALUE SEGSIZE BY REFERENCE NCASE
           PERFORM VARYING CASE-NO FROM 1 BY 1 UNTIL CASE-NO > NCASE
               PERFORM MC-PICK
               PERFORM MC-CASE
               ADD 1 TO N-MC
           END-PERFORM.

       MC-PICK.
           CALL STATIC "rmcob_pick" USING G-F2
               BY VALUE CASE-NO BY REFERENCE P-F(2)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F3
               BY VALUE CASE-NO BY REFERENCE P-F(3)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F4
               BY VALUE CASE-NO BY REFERENCE P-F(4)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F5
               BY VALUE CASE-NO BY REFERENCE P-F(5)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F6
               BY VALUE CASE-NO BY REFERENCE P-F(6)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F7
               BY VALUE CASE-NO BY REFERENCE P-F(7)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F8
               BY VALUE CASE-NO BY REFERENCE P-F(8)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F9
               BY VALUE CASE-NO BY REFERENCE P-F(9)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F10
               BY VALUE CASE-NO BY REFERENCE P-F(10)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F11
               BY VALUE CASE-NO BY REFERENCE P-F(11)
               BY VALUE SEGSIZE BY REFERENCE NG
           CALL STATIC "rmcob_pick" USING G-F12
               BY VALUE CASE-NO BY REFERENCE P-F(12)
               BY VALUE SEGSIZE BY REFERENCE NG.

       MC-CASE.
           COMPUTE M-DIM = FUNCTION NUMVAL(P-F(2)(1:20))
           MOVE M-DIM TO M-SZ
           CALL STATIC "rmcob_parse_list" USING P-F(3) VALS(1)
               BY VALUE MAXN BY REFERENCE NV
           CALL STATIC "rmcob_parse_list" USING P-F(4) EST(1)
               BY VALUE 200 BY REFERENCE NE
           CALL STATIC "rmcob_parse_list" USING P-F(5) COV(1)
               BY VALUE MAXN BY REFERENCE NC
           CALL STATIC "rmcob_parse_list" USING P-F(6) PS(1)
               BY VALUE 200 BY REFERENCE NP
           COMPUTE NS = FUNCTION NUMVAL(P-F(7)(1:20))
           MOVE NV TO L1
           MOVE NE TO L2
           MOVE NC TO L3
           MOVE NS TO L4
           MOVE 0 TO NG
           MOVE 0 TO RM-DETAIL-SET
           MOVE -1 TO STATUS-CODE
           IF NS > 20000
               MOVE "work length exceeds the test table" TO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           IF F1(1:23) = "mc_multivariate_summary"
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NE
                   MOVE EST(I) TO SEST(I)
               END-PERFORM
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NC
                   MOVE COV(I) TO SCOV(I)
               END-PERFORM
               CALL STATIC "rm_gum_mc_multivariate_summary" USING
                   BY REFERENCE VALS(1) BY VALUE L1 M-SZ
                   BY REFERENCE SEST(1) BY VALUE L2
                   BY REFERENCE SCOV(1) BY VALUE L3
                   BY REFERENCE U32-OUT RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
               IF STATUS-CODE = 0
                   PERFORM VARYING I FROM 1 BY 1 UNTIL I > NE
                       ADD 1 TO NG
                       MOVE SEST(I) TO GOTS(NG)
                   END-PERFORM
                   PERFORM VARYING I FROM 1 BY 1 UNTIL I > NC
                       ADD 1 TO NG
                       MOVE SCOV(I) TO GOTS(NG)
                   END-PERFORM
               END-IF
           ELSE
               MOVE 0 TO STATUS-CODE
           END-IF
           PERFORM VARYING J FROM 1 BY 1
               UNTIL J > NP OR STATUS-CODE NOT = 0
               CALL STATIC "rm_gum_mc_coverage_region_factor" USING
                   BY REFERENCE VALS(1) BY VALUE L1 M-SZ
                   BY REFERENCE EST(1) BY VALUE L2
                   BY REFERENCE COV(1) BY VALUE L3 PS(J)
                   BY REFERENCE WORK-T(1) BY VALUE L4
                   BY REFERENCE OUTM(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
               IF STATUS-CODE = 0
                   ADD 1 TO NG
                   MOVE OUTM(1) TO GOTS(NG)
               END-IF
           END-PERFORM
           MOVE P-F(8)(1:64) TO ERR-WANT
           IF ERR-WANT(1:1) NOT = "-"
               ADD 1 TO N-ERRORS
               PERFORM CHECK-ERROR
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO N-ROWS
           IF STATUS-CODE NOT = 0
               STRING FUNCTION TRIM(F1) ": unexpected error status"
                   DELIMITED BY SIZE INTO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           CALL STATIC "rmcob_parse_list" USING P-F(10) SCALES(1)
               BY VALUE MAXBIG BY REFERENCE NS
           CALL STATIC "rmcob_parse_list" USING P-F(11) K-V
               BY VALUE 1 BY REFERENCE NW
           CALL STATIC "rmcob_parse_list" USING P-F(9) WANTS(1)
               BY VALUE MAXBIG BY REFERENCE NW
           IF NW NOT = NG
               MOVE "wrong number of results" TO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           PERFORM COMPARE-LIST
           CALL STATIC "rmcob_parse_list" USING P-F(12) WANTS(1)
               BY VALUE MAXBIG BY REFERENCE NW
           PERFORM COMPARE-LIST.

      *> ---- values.tsv: sensitivity_coefficients, model in a C helper ----
       REPLAY-SENS.
           PERFORM OPEN-CASES
           PERFORM UNTIL 1 = 0
               READ CASES AT END EXIT PERFORM END-READ
               IF CASE-LINE(1:24) = "sensitivity_coefficients"
                   MOVE SPACES TO F1 F2 G-F2 G-F3 G-F4 G-F5 G-F6 G-F7
                       G-F8 G-F9 G-F10 G-F11
                   UNSTRING CASE-LINE DELIMITED BY WS-TAB INTO
                       F1 F2 G-F2 G-F3 G-F4 G-F5 G-F6 G-F7 G-F8 G-F9
                       G-F10
                   PERFORM SENS-ROW
               END-IF
           END-PERFORM
           CLOSE CASES.

       SENS-ROW.
           MOVE F2 TO W-NAME
           CALL STATIC "rmcob_parse_list" USING G-F3 ARGS(1)
               BY VALUE MAXN BY REFERENCE NARGS
           CALL STATIC "rmcob_taylor_model" USING F2
               BY REFERENCE MODEL-PTR
           MOVE NARGS TO L1
           MOVE NARGS TO L2
           MOVE 0 TO RM-DETAIL-SET
           MOVE 0 TO OUT4(1)
           CALL STATIC "rm_gum_sensitivity_coefficients" USING
               BY VALUE MODEL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE ARGS(1) BY VALUE L1
               BY REFERENCE COV(1) BY VALUE L2
               BY REFERENCE OUT4(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           ADD 1 TO N-SENS
           MOVE G-F4(1:64) TO ERR-WANT
           IF ERR-WANT(1:1) NOT = "-"
               ADD 1 TO N-ERRORS
               PERFORM CHECK-ERROR
               EXIT PARAGRAPH
           END-IF
           IF STATUS-CODE NOT = 0
               MOVE "sensitivity_coefficients: unexpected status"
                   TO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           MOVE 0 TO SEG-POS
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 64
               IF F2(I:1) = "/"
                   MOVE I TO SEG-POS
               END-IF
           END-PERFORM
           MOVE SPACES TO SEG-TXT
           MOVE F2(SEG-POS + 1:) TO SEG-TXT
           IF SEG-TXT(1:1) = "y"
               MOVE OUT4(1) TO GOTS(1)
           ELSE
               COMPUTE J = FUNCTION NUMVAL(SEG-TXT(2:)) + 1
               MOVE COV(J) TO GOTS(1)
           END-IF
           CALL STATIC "rmcob_parse_list" USING G-F6 WANTS(1)
               BY VALUE 1 BY REFERENCE NW
           CALL STATIC "rmcob_parse_list" USING G-F8 SCALES(1)
               BY VALUE 1 BY REFERENCE NW
           CALL STATIC "rmcob_parse_list" USING G-F9 K-V
               BY VALUE 1 BY REFERENCE NW
           MOVE 1 TO NW
           PERFORM COMPARE-LIST
           CALL STATIC "rmcob_parse_list" USING G-F10 WANTS(1)
               BY VALUE 1 BY REFERENCE NW
           IF NW = 1
               PERFORM COMPARE-LIST
           END-IF.

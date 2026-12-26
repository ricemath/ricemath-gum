      *> Tests of the COBOL binding for the conformity and comparison functions.
      *> Arguments: tests/data/comparison.tsv, tests/data/conformity.tsv (read in place).
      *> Each row is replayed through CALL STATIC at the tolerance of the Rust test.
      *> A row with an error must give the error of the row. The program ends with
      *> return code 1 on a fault, and when a function has no valid or no invalid row.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECKSCORES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION LINE SEQUENTIAL FILE STATUS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD  CASES.
       01  CASE-LINE                   PIC X(2000).
       WORKING-STORAGE SECTION.
       COPY "ricemath_gum.cpy".
       01  WS-PATH                     PIC X(512).
       01  WS-FS                       PIC XX.
       01  WS-TAB                      PIC X VALUE X"09".
       01  FAILURES                    BINARY-LONG VALUE 0.
       01  N-ROWS                      BINARY-LONG VALUE 0.
       01  FILE-KIND                   BINARY-LONG VALUE 0.
       01  F1                          PIC X(64).
       01  F2                          PIC X(800).
       01  F3                          PIC X(800).
       01  F4                          PIC X(800).
       01  F5                          PIC X(800).
       01  F6                          PIC X(800).
       01  F7                          PIC X(800).
       01  F8                          PIC X(800).
       01  W-NAME                      PIC X(64).
       01  A-TEXT                      PIC X(800).
       01  B-TEXT                      PIC X(800).
       01  IDX-TEXT                    PIC X(64).
       01  EXP-TEXT                    PIC X(800).
       01  TOL-TEXT                    PIC X(64).
       01  ERR-WANT                    PIC X(64).
       01  ERR-FIELD                   PIC X(32).
       01  ERR-TEXT                    PIC X(64).
       01  LABEL-TEXT                  PIC X(120).
       01  SLEN                        BINARY-LONG.
       01  ARGS                        COMP-2 OCCURS 64.
       01  BARGS                       COMP-2 OCCURS 64.
       01  OUTS                        COMP-2 OCCURS 8.
       01  WANTS                       COMP-2 OCCURS 8.
       01  TOL-V                       COMP-2 OCCURS 1.
       01  IDX-V                       COMP-2 OCCURS 1.
       01  K-V                         COMP-2.
       01  SCALE-V                     COMP-2.
       01  PROB-OUT                    COMP-2.
       01  NA                          BINARY-LONG.
       01  NB                          BINARY-LONG.
       01  NW                          BINARY-LONG.
       01  NT                          BINARY-LONG.
       01  NI                          BINARY-LONG.
       01  NOUT                        BINARY-LONG.
       01  I                           BINARY-LONG.
       01  OK                          BINARY-LONG.
       01  REL-MODE                    BINARY-LONG.
       01  CLASS-KIND                  BINARY-LONG.
       01  RULE-V                      BINARY-LONG.
       01  INT-OUT                     BINARY-LONG.
       01  DEC-OUT                     BINARY-LONG.
       01  L1                          BINARY-DOUBLE UNSIGNED.
       01  L2                          BINARY-DOUBLE UNSIGNED.
       01  L3                          BINARY-DOUBLE UNSIGNED.
       01  STATUS-CODE                 BINARY-LONG.
       01  KIND                        BINARY-LONG.
       01  WANT-KIND                   BINARY-LONG.
       01  FN-IX                       BINARY-LONG.
       01  N-FN                        BINARY-LONG VALUE 21.
       01  FN-TABLE.
           05  FN-ENTRY OCCURS 21.
               10  FN-NAME             PIC X(48).
               10  FN-VALID            BINARY-LONG VALUE 0.
               10  FN-INVALID          BINARY-LONG VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARA.

           MOVE "conformity_probability" TO FN-NAME(1)
           MOVE "nonconformance_probability" TO FN-NAME(2)
           MOVE "acceptance_limits" TO FN-NAME(3)
           MOVE "guard_band_simple" TO FN-NAME(4)
           MOVE "acceptance_limits_guarded" TO FN-NAME(5)
           MOVE "conformity_decision" TO FN-NAME(6)
           MOVE "measurement_capability_index" TO FN-NAME(7)
           MOVE "test_uncertainty_ratio" TO FN-NAME(8)
           MOVE "consumer_risk" TO FN-NAME(9)
           MOVE "producer_risk" TO FN-NAME(10)
           MOVE "en_number" TO FN-NAME(11)
           MOVE "zeta_score" TO FN-NAME(12)
           MOVE "z_score" TO FN-NAME(13)
           MOVE "z_prime_score" TO FN-NAME(14)
           MOVE "score_class" TO FN-NAME(15)
           MOVE "degree_of_equivalence" TO FN-NAME(16)
           MOVE "pairwise_degree_of_equivalence" TO FN-NAME(17)
           MOVE "degree_of_equivalence_to_weighted_mean" TO FN-NAME(18)
           MOVE "consistency_chi_square" TO FN-NAME(19)
           MOVE "consensus_dersimonian_laird" TO FN-NAME(20)
           MOVE "consensus_mandel_paule" TO FN-NAME(21)
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           MOVE 1 TO FILE-KIND
           PERFORM REPLAY-FILE
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           MOVE 2 TO FILE-KIND
           PERFORM REPLAY-FILE
           PERFORM CHECK-INVALID-PAIRWISE
           PERFORM VARYING FN-IX FROM 1 BY 1 UNTIL FN-IX > N-FN
      *        score_class is withdrawn (docs/WITHDRAWN.md): no rows.
               IF FN-IX NOT = 15 AND
                  (FN-VALID(FN-IX) = 0 OR FN-INVALID(FN-IX) = 0)
                   STRING FUNCTION TRIM(FN-NAME(FN-IX))
                       ": needs a valid row and an invalid row"
                       DELIMITED BY SIZE INTO LABEL-TEXT
                   PERFORM FAIL-PARA
               END-IF
           END-PERFORM
           DISPLAY "cobol scores: " N-ROWS " rows, "
               FAILURES " failure(s)"
           IF FAILURES > 0
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "cobol scores: all checks passed"
           MOVE 0 TO RETURN-CODE
           STOP RUN.

       FAIL-PARA.
           ADD 1 TO FAILURES
           IF FAILURES <= 20
               DISPLAY "FAIL: " FUNCTION TRIM(LABEL-TEXT)
           END-IF.

       *> The data files have no invalid row for the pairwise function: a negative
       *> uncertainty is invalid.
       CHECK-INVALID-PAIRWISE.
           MOVE "pairwise_degree_of_equivalence" TO W-NAME
           MOVE 17 TO FN-IX
           MOVE 1 TO ARGS(1)
           MOVE -1 TO ARGS(2)
           MOVE 2 TO ARGS(3)
           MOVE 1 TO ARGS(4)
           MOVE "InvalidInput:u_x" TO ERR-WANT
           PERFORM F-17
           ADD 1 TO FN-INVALID(FN-IX)
           PERFORM CHECK-ERROR.

       REPLAY-FILE.
           MOVE "00" TO WS-FS
           OPEN INPUT CASES
           IF WS-FS NOT = "00"
               MOVE "cannot open a data file" TO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           PERFORM UNTIL WS-FS NOT = "00"
               READ CASES
                   AT END MOVE "10" TO WS-FS
                   NOT AT END PERFORM ONE-LINE
               END-READ
           END-PERFORM
           CLOSE CASES.

       *> Comparison columns: function, variant, p, q, i, error, o.
       *> Conformity columns: fn, args, error, O, X, mode, tol f64, tol f32.
       ONE-LINE.
           IF CASE-LINE(1:1) = "#" OR CASE-LINE(1:8) = "function"
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F1 F2 F3 F4 F5 F6 F7 F8
           UNSTRING CASE-LINE DELIMITED BY WS-TAB
               INTO F1 F2 F3 F4 F5 F6 F7 F8
           MOVE 0 TO CLASS-KIND
           IF FILE-KIND = 1
               MOVE F1 TO W-NAME
               MOVE F3 TO A-TEXT
               MOVE F4 TO B-TEXT
               MOVE F5 TO IDX-TEXT
               MOVE F6 TO ERR-WANT
               MOVE F7 TO EXP-TEXT
               MOVE "1e-12" TO TOL-TEXT
               MOVE 1 TO REL-MODE
               EVALUATE FUNCTION TRIM(F2)
                   WHEN "Zeta" MOVE 1 TO CLASS-KIND
                   WHEN "Z" MOVE 2 TO CLASS-KIND
                   WHEN "ZPrime" MOVE 3 TO CLASS-KIND
                   WHEN OTHER MOVE 0 TO CLASS-KIND
               END-EVALUATE
           ELSE
               IF F1 = "decision"
                   MOVE "conformity_decision" TO W-NAME
               ELSE
                   MOVE F1 TO W-NAME
               END-IF
               MOVE F2 TO A-TEXT
               MOVE "-" TO B-TEXT
               MOVE "0" TO IDX-TEXT
               MOVE F3 TO ERR-WANT
               MOVE F4 TO EXP-TEXT
               MOVE F7 TO TOL-TEXT
               MOVE 0 TO REL-MODE
               IF F6(1:3) = "rel"
                   MOVE 1 TO REL-MODE
               END-IF
               COMPUTE SLEN = FUNCTION LENGTH(FUNCTION TRIM(A-TEXT))
               INSPECT A-TEXT(1:SLEN) REPLACING ALL " " BY ","
           END-IF
           PERFORM VARYING FN-IX FROM 1 BY 1
               UNTIL FN-IX > N-FN OR W-NAME = FN-NAME(FN-IX)
               CONTINUE
           END-PERFORM
           IF FN-IX > N-FN
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO N-ROWS
           PERFORM RUN-ROW.

       RUN-ROW.
           CALL STATIC "rmcob_parse_list" USING A-TEXT ARGS(1)
               BY VALUE 64 BY REFERENCE NA
           CALL STATIC "rmcob_parse_list" USING B-TEXT BARGS(1)
               BY VALUE 64 BY REFERENCE NB
           CALL STATIC "rmcob_parse_list" USING IDX-TEXT IDX-V(1)
               BY VALUE 1 BY REFERENCE NI
           CALL STATIC "rmcob_parse_list" USING TOL-TEXT TOL-V(1)
               BY VALUE 1 BY REFERENCE NT
           MOVE NA TO L1
           MOVE NB TO L2
           MOVE 0 TO L3
           IF NI > 0
               MOVE IDX-V(1) TO L3
           END-IF
           IF FN-IX = 15
               MOVE 1 TO NA
           END-IF
           MOVE 0 TO NOUT
           EVALUATE FN-IX
               WHEN 1 PERFORM F-1
               WHEN 2 PERFORM F-2
               WHEN 3 PERFORM F-3
               WHEN 4 PERFORM F-4
               WHEN 5 PERFORM F-5
               WHEN 6 PERFORM F-6
               WHEN 7 PERFORM F-7
               WHEN 8 PERFORM F-8
               WHEN 9 PERFORM F-9
               WHEN 10 PERFORM F-10
               WHEN 11 PERFORM F-11
               WHEN 12 PERFORM F-12
               WHEN 13 PERFORM F-13
               WHEN 14 PERFORM F-14
               WHEN 15 PERFORM F-15
               WHEN 16 PERFORM F-16
               WHEN 17 PERFORM F-17
               WHEN 18 PERFORM F-18
               WHEN 19 PERFORM F-19
               WHEN 20 PERFORM F-20
               WHEN 21 PERFORM F-21
           END-EVALUATE
           IF ERR-WANT(1:1) NOT = "-"
               ADD 1 TO FN-INVALID(FN-IX)
               PERFORM CHECK-ERROR
           ELSE
               ADD 1 TO FN-VALID(FN-IX)
               PERFORM COMPARE-OUTPUTS
           END-IF.

       COMPARE-OUTPUTS.
           IF STATUS-CODE NOT = 0
               STRING FUNCTION TRIM(W-NAME) ": unexpected error"
                   DELIMITED BY SIZE INTO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           IF FN-IX = 6
               IF EXP-TEXT(1:1) = "A"
                   MOVE 0 TO WANTS(1)
               ELSE
                   MOVE 1 TO WANTS(1)
               END-IF
               CALL STATIC "rmcob_parse_list" USING EXP-TEXT(3:)
                   WANTS(2) BY VALUE 1 BY REFERENCE NW
               ADD 1 TO NW
           ELSE
               CALL STATIC "rmcob_parse_list" USING EXP-TEXT WANTS(1)
                   BY VALUE 8 BY REFERENCE NW
           END-IF
           IF NW NOT = NOUT
               STRING FUNCTION TRIM(W-NAME) ": result count differs"
                   DELIMITED BY SIZE INTO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           COMPUTE K-V = TOL-V(1) * 4503599627370496
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
               IF REL-MODE = 1
                   COMPUTE SCALE-V = FUNCTION ABS(WANTS(I))
               ELSE
                   MOVE 1 TO SCALE-V
               END-IF
               CALL STATIC "rmcob_close" USING OUTS(I) WANTS(I) K-V
                   SCALE-V OK
               IF OK = 0
                   STRING FUNCTION TRIM(W-NAME)
                       ": value differs from the data"
                       DELIMITED BY SIZE INTO LABEL-TEXT
                   PERFORM FAIL-PARA
               END-IF
           END-PERFORM.

       *> Compare the error of the last call with ERR-WANT: "NoValue",
       *> "InvalidInput:name" or a bare name.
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


       F-1.
           CALL STATIC "rm_gum_conformity_probability" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4) ARGS(5)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-2.
           CALL STATIC "rm_gum_nonconformance_probability" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4) ARGS(5)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-3.
           CALL STATIC "rm_gum_acceptance_limits" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 2 TO NOUT.
       
       F-4.
           CALL STATIC "rm_gum_guard_band_simple" USING
               BY VALUE ARGS(1) ARGS(2)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-5.
           CALL STATIC "rm_gum_acceptance_limits_guarded" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 2 TO NOUT.
       
       F-6.
           MOVE ARGS(5) TO RULE-V
           CALL STATIC "rm_gum_conformity_decision" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4) RULE-V ARGS(6)
               BY REFERENCE DEC-OUT PROB-OUT RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE DEC-OUT TO OUTS(1)
           MOVE PROB-OUT TO OUTS(2)
           MOVE 2 TO NOUT.
       
       F-7.
           CALL STATIC "rm_gum_measurement_capability_index" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-8.
           CALL STATIC "rm_gum_test_uncertainty_ratio" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-9.
           CALL STATIC "rm_gum_consumer_risk" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4)
                   ARGS(5) ARGS(6) ARGS(7)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-10.
           CALL STATIC "rm_gum_producer_risk" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4)
                   ARGS(5) ARGS(6) ARGS(7)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-11.
           CALL STATIC "rm_gum_en_number" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-12.
           CALL STATIC "rm_gum_zeta_score" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-13.
           CALL STATIC "rm_gum_z_score" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-14.
           CALL STATIC "rm_gum_z_prime_score" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 1 TO NOUT.
       
       F-15.
           CALL STATIC "rm_gum_score_class" USING
               BY VALUE ARGS(1) CLASS-KIND
               BY REFERENCE INT-OUT RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE INT-OUT TO OUTS(1)
           MOVE 1 TO NOUT.
       
       F-16.
           CALL STATIC "rm_gum_degree_of_equivalence" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4) ARGS(5)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 3 TO NOUT.
       
       F-17.
           CALL STATIC "rm_gum_pairwise_degree_of_equivalence" USING
               BY VALUE ARGS(1) ARGS(2) ARGS(3) ARGS(4)
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 3 TO NOUT.
       
       F-18.
           CALL STATIC
        "rm_gum_degree_of_equivalence_to_weighted_mean" USING
               BY REFERENCE ARGS(1) BY VALUE L1
               BY REFERENCE BARGS(1) BY VALUE L2 L3
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 3 TO NOUT.
       
       F-19.
           CALL STATIC "rm_gum_consistency_chi_square" USING
               BY REFERENCE ARGS(1) BY VALUE L1
               BY REFERENCE BARGS(1) BY VALUE L2
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 3 TO NOUT.
       
       F-20.
           CALL STATIC "rm_gum_consensus_dersimonian_laird" USING
               BY REFERENCE ARGS(1) BY VALUE L1
               BY REFERENCE BARGS(1) BY VALUE L2
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 3 TO NOUT.
       
       F-21.
           CALL STATIC "rm_gum_consensus_mandel_paule" USING
               BY REFERENCE ARGS(1) BY VALUE L1
               BY REFERENCE BARGS(1) BY VALUE L2
               BY REFERENCE OUTS(1) RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE 3 TO NOUT.
       

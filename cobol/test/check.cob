      *> Tests of the COBOL binding. Arguments: the fixture file and the output of the C
      *> reference program. Each row of both files is replayed through CALL; then the
      *> error paths are checked. The program ends with return code 1 on a fault.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECK.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION LINE SEQUENTIAL FILE STATUS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD  CASES.
       01  CASE-LINE                   PIC X(4000).
       WORKING-STORAGE SECTION.
       COPY "ricemath_gum.cpy".
       01  WS-PATH                     PIC X(512).
       01  WS-FS                       PIC XX.
       01  WS-TAB                      PIC X VALUE X"09".
       01  FAILURES                    BINARY-LONG VALUE 0.
       01  N-FIXTURE                   BINARY-LONG VALUE 0.
       01  N-REFERENCE                 BINARY-LONG VALUE 0.
       01  N-ERROR                     BINARY-LONG VALUE 0.
       01  F1                          PIC X(64).
       01  F2                          PIC X(400).
       01  F3                          PIC X(16).
       01  F4                          PIC X(3000).
       01  F5                          PIC X(64).
       01  F6                          PIC X(16).
       01  F7                          PIC X(64).
       01  F8                          PIC X(64).
       01  F9                          PIC X(64).
       01  F10                         PIC X(16).
       01  ARGS                        COMP-2 OCCURS 100.
       01  WANTS                       COMP-2 OCCURS 8.
       01  GOT                         COMP-2 OCCURS 8.
       01  NARGS                       BINARY-LONG.
       01  NWANT                       BINARY-LONG.
       01  MAXN                        BINARY-LONG VALUE 90.
       01  MAXW                        BINARY-LONG VALUE 8.
       01  N                           BINARY-LONG.
       01  N1                          BINARY-LONG.
       01  N2                          BINARY-LONG.
       01  I                           BINARY-LONG.
       01  P2                          BINARY-LONG.
       01  P3                          BINARY-LONG.
       01  L1                          BINARY-DOUBLE UNSIGNED.
       01  L2                          BINARY-DOUBLE UNSIGNED.
       01  L3                          BINARY-DOUBLE UNSIGNED.
       01  STATUS-CODE                 BINARY-LONG.
       01  WANT-STATUS                 BINARY-LONG.
       01  KIND                        BINARY-LONG.
       01  WANT-KIND                   BINARY-LONG.
       01  OK                          BINARY-LONG.
       01  Y                           COMP-2.
       01  O                           COMP-2.
       01  SCALE-V                     COMP-2.
       01  K-V                         COMP-2.
       01  ZERO-V                      COMP-2 VALUE 0.
       01  ONE-V                       COMP-2 VALUE 1.
       01  W-NAME                      PIC X(64).
       01  Y32                         COMP-1.
       01  BITS                        BINARY-DOUBLE UNSIGNED.
       01  U32M                        BINARY-LONG UNSIGNED.
       01  TEXT-PTR                    USAGE POINTER.
       01  NULL-PTR                    USAGE POINTER VALUE NULL.
       01  TXT                         PIC X(64).
       01  LABEL-TEXT                  PIC X(120).
       01  ERR-NAME                    PIC X(40).
       01  ERR-FIELD                   PIC X(32).
       LINKAGE SECTION.
       01  TEXT-IN                     PIC X(64).
       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           PERFORM REPLAY-FIXTURES
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           PERFORM REPLAY-REFERENCE
           PERFORM CHECK-ERRORS
           DISPLAY "cobol binding: " N-FIXTURE " fixture rows, "
               N-REFERENCE " C reference rows, " N-ERROR " error checks"
           IF FAILURES > 0
               DISPLAY "FAILED: " FAILURES " check(s)"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "cobol binding: all checks passed"
           MOVE 0 TO RETURN-CODE
           STOP RUN.

       FAIL-PARA.
           ADD 1 TO FAILURES
           IF FAILURES <= 20
               DISPLAY "FAIL: " FUNCTION TRIM(LABEL-TEXT)
           END-IF.

       SPLIT-LINE.
           MOVE SPACES TO F1 F2 F3 F4 F5 F6 F7 F8 F9 F10
           UNSTRING CASE-LINE DELIMITED BY WS-TAB INTO
               F1 F2 F3 F4 F5 F6 F7 F8 F9 F10.

       REPLAY-FIXTURES.
           OPEN INPUT CASES
           IF WS-FS NOT = "00"
               MOVE "cannot open the fixture file" TO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           PERFORM UNTIL 1 = 0
               READ CASES AT END EXIT PERFORM END-READ
               IF CASE-LINE(1:1) = "#" OR CASE-LINE(1:8) = "function"
                   CONTINUE
               ELSE
                   PERFORM SPLIT-LINE
                   PERFORM FIXTURE-ROW
               END-IF
           END-PERFORM
           CLOSE CASES.

       FIXTURE-ROW.
           MOVE F1 TO W-NAME
           IF NOT (W-NAME = "normal_cdf" OR "normal_quantile"
               OR "student_t_cdf" OR "student_t_quantile"
               OR "coverage_factor" OR "expanded_uncertainty"
               OR "coverage_probability" OR "type_b_degrees_of_freedom"
               OR "combined_standard_uncertainty"
               OR "combined_standard_uncertainty_correlated"
               OR "combined_standard_uncertainty_covariance"
               OR "effective_degrees_of_freedom")
               EXIT PARAGRAPH
           END-IF
           MOVE 0 TO N
           IF F3(1:1) NOT = "-"
               COMPUTE N = FUNCTION NUMVAL(F3)
           END-IF
           CALL STATIC "rmcob_parse_list" USING F4 ARGS(1)
               BY VALUE MAXN BY REFERENCE NARGS
           MOVE 0 TO RM-DETAIL-SET
           MOVE 0 TO Y
           PERFORM CALL-FIXTURE
           ADD 1 TO N-FIXTURE
           MOVE SPACES TO LABEL-TEXT
           STRING FUNCTION TRIM(F1) " " FUNCTION TRIM(F2)
               DELIMITED BY SIZE INTO LABEL-TEXT
           IF F5(1:1) = "-"
               CALL STATIC "rmcob_parse_list" USING F7 O
                   BY VALUE 1 BY REFERENCE NWANT
               CALL STATIC "rmcob_parse_list" USING F9 SCALE-V
                   BY VALUE 1 BY REFERENCE NWANT
               CALL STATIC "rmcob_parse_list" USING F10 K-V
                   BY VALUE 1 BY REFERENCE NWANT
               IF STATUS-CODE NOT = 0
                   STRING FUNCTION TRIM(F1) " " FUNCTION TRIM(F2)
                       ": unexpected error status"
                       DELIMITED BY SIZE INTO LABEL-TEXT
                   PERFORM FAIL-PARA
               ELSE
                   CALL STATIC "rmcob_close" USING Y O K-V SCALE-V OK
                   IF OK = 0
                       STRING FUNCTION TRIM(F1) " " FUNCTION TRIM(F2)
                           ": value differs from the fixture"
                           DELIMITED BY SIZE INTO LABEL-TEXT
                       PERFORM FAIL-PARA
                   END-IF
               END-IF
           ELSE
               PERFORM CHECK-ERROR-ROW
           END-IF.

       CHECK-ERROR-ROW.
           EVALUATE TRUE
               WHEN F5(1:7) = "NoValue"
                   MOVE RM-GUM-NO-VALUE TO WANT-KIND
               WHEN F5(1:13) = "NoConvergence"
                   MOVE RM-GUM-NO-CONVERGENCE TO WANT-KIND
               WHEN OTHER
                   MOVE RM-GUM-INVALID-INPUT TO WANT-KIND
           END-EVALUATE
           IF STATUS-CODE = 0
               STRING FUNCTION TRIM(F1) ": expected " FUNCTION TRIM(F5)
                   DELIMITED BY SIZE INTO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           CALL STATIC "rm_gum_error_kind" USING BY VALUE STATUS-CODE
               RETURNING KIND
           IF KIND NOT = WANT-KIND
               STRING FUNCTION TRIM(F1) ": wrong error kind for "
                   FUNCTION TRIM(F5) DELIMITED BY SIZE INTO LABEL-TEXT
               PERFORM FAIL-PARA
           ELSE
               IF F5(1:13) = "InvalidInput:"
                   PERFORM DETAIL-FIELD-TEXT
                   IF ERR-FIELD NOT = F5(14:)
                       STRING FUNCTION TRIM(F1) ": wrong argument name "
                           FUNCTION TRIM(ERR-FIELD)
                           DELIMITED BY SIZE INTO LABEL-TEXT
                       PERFORM FAIL-PARA
                   END-IF
               END-IF
           END-IF.

       DETAIL-FIELD-TEXT.
           MOVE SPACES TO ERR-FIELD
           UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO ERR-FIELD.

      *> One call of the fixture file. N is the length of the first slice.
       CALL-FIXTURE.
           MOVE -1 TO STATUS-CODE
           MOVE FUNCTION MIN(N, NARGS) TO N1
           COMPUTE N2 = FUNCTION MIN(2 * N, NARGS)
           COMPUTE P2 = N1 + 1
           COMPUTE P3 = N2 + 1
           MOVE N1 TO L1
           COMPUTE L2 = NARGS - N1
           EVALUATE W-NAME
             WHEN "normal_cdf"
               CALL STATIC "rm_gum_normal_cdf" USING BY VALUE ARGS(1)
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "normal_quantile"
               CALL STATIC "rm_gum_normal_quantile" USING
                   BY VALUE ARGS(1)
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "student_t_cdf"
               CALL STATIC "rm_gum_student_t_cdf" USING
                   BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "student_t_quantile"
               CALL STATIC "rm_gum_student_t_quantile" USING
                   BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "coverage_factor"
               CALL STATIC "rm_gum_coverage_factor" USING
                   BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "expanded_uncertainty"
               CALL STATIC "rm_gum_expanded_uncertainty" USING
                   BY VALUE ARGS(1) ARGS(2) ARGS(3)
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "coverage_probability"
               CALL STATIC "rm_gum_coverage_probability" USING
                   BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "type_b_degrees_of_freedom"
               CALL STATIC "rm_gum_type_b_degrees_of_freedom" USING
                   BY VALUE ARGS(1)
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "combined_standard_uncertainty"
               CALL STATIC "rm_gum_combined_standard_uncertainty" USING
                   BY REFERENCE ARGS(1) BY VALUE L1
                   BY REFERENCE ARGS(P2) BY VALUE L2
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "combined_standard_uncertainty_covariance"
               CALL STATIC
                   "rm_gum_combined_standard_uncertainty_covariance"
                   USING
                   BY REFERENCE ARGS(1) BY VALUE L1
                   BY REFERENCE ARGS(P2) BY VALUE L2
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "combined_standard_uncertainty_correlated"
               COMPUTE L2 = N2 - N1
               COMPUTE L3 = NARGS - N2
               CALL STATIC
                   "rm_gum_combined_standard_uncertainty_correlated"
                   USING
                   BY REFERENCE ARGS(1) BY VALUE L1
                   BY REFERENCE ARGS(P2) BY VALUE L2
                   BY REFERENCE ARGS(P3) BY VALUE L3
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "effective_degrees_of_freedom"
               COMPUTE L2 = N2 - N1
               COMPUTE L3 = NARGS - N2
               CALL STATIC "rm_gum_effective_degrees_of_freedom" USING
                   BY REFERENCE ARGS(1) BY VALUE L1
                   BY REFERENCE ARGS(P2) BY VALUE L2
                   BY REFERENCE ARGS(P3) BY VALUE L3
                   BY REFERENCE Y RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
           END-EVALUATE.

       REPLAY-REFERENCE.
           OPEN INPUT CASES
           IF WS-FS NOT = "00"
               MOVE "cannot open the reference file" TO LABEL-TEXT
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           PERFORM UNTIL 1 = 0
               READ CASES AT END EXIT PERFORM END-READ
               IF CASE-LINE(1:1) NOT = SPACE
                   PERFORM SPLIT-LINE
                   PERFORM REFERENCE-ROW
               END-IF
           END-PERFORM
           CLOSE CASES.

       REFERENCE-ROW.
           MOVE F1 TO W-NAME
           MOVE F1 TO LABEL-TEXT
           CALL STATIC "rmcob_parse_list" USING F2 ARGS(1)
               BY VALUE MAXN BY REFERENCE NARGS
           COMPUTE WANT-STATUS = FUNCTION NUMVAL(F3)
           CALL STATIC "rmcob_parse_list" USING F4 WANTS(1)
               BY VALUE MAXW BY REFERENCE NWANT
           COMPUTE N = NARGS / 2
           MOVE N TO L1
           COMPUTE P2 = N + 1
           MOVE -1 TO STATUS-CODE
           MOVE 0 TO RM-DETAIL-SET
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
               MOVE 0 TO GOT(I)
           END-PERFORM
           PERFORM CALL-REFERENCE
           ADD 1 TO N-REFERENCE
           IF STATUS-CODE = -1
               STRING FUNCTION TRIM(F1) ": no COBOL call for this case"
                   DELIMITED BY SIZE INTO LABEL-TEXT
               PERFORM FAIL-PARA
           ELSE
               IF STATUS-CODE NOT = WANT-STATUS
                   STRING FUNCTION TRIM(F1)
                       ": status differs from the C library"
                       DELIMITED BY SIZE INTO LABEL-TEXT
                   PERFORM FAIL-PARA
               ELSE
                   IF STATUS-CODE = 0
                       PERFORM VARYING I FROM 1 BY 1 UNTIL I > NWANT
                           CALL STATIC "rmcob_close" USING GOT(I)
                               WANTS(I) ZERO-V ONE-V OK
                           IF OK = 0
                               STRING FUNCTION TRIM(F1)
                                   ": value differs from the C library"
                                   DELIMITED BY SIZE INTO LABEL-TEXT
                               PERFORM FAIL-PARA
                           END-IF
                       END-PERFORM
                   END-IF
               END-IF
           END-IF.

       CALL-REFERENCE.
           EVALUATE W-NAME
             WHEN "type_b_rectangular"
               CALL STATIC "rm_gum_type_b_rectangular" USING
                   BY VALUE ARGS(1)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "type_b_triangular"
               CALL STATIC "rm_gum_type_b_triangular" USING
                   BY VALUE ARGS(1)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "type_b_arcsine"
               CALL STATIC "rm_gum_type_b_arcsine" USING
                   BY VALUE ARGS(1)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "type_b_degrees_of_freedom"
               CALL STATIC "rm_gum_type_b_degrees_of_freedom" USING
                   BY VALUE ARGS(1)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "type_b_trapezoidal"
               CALL STATIC "rm_gum_type_b_trapezoidal" USING
                   BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "type_b_curvilinear_trapezoidal"
               CALL STATIC "rm_gum_type_b_curvilinear_trapezoidal"
                   USING BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "coverage_factor_trapezoidal"
               CALL STATIC "rm_gum_coverage_factor_trapezoidal" USING
                   BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "coverage_probability_trapezoidal"
               CALL STATIC "rm_gum_coverage_probability_trapezoidal"
                   USING BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "coverage_factor_arcsine"
               CALL STATIC "rm_gum_coverage_factor_arcsine" USING
                   BY VALUE ARGS(1)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "coverage_region_probability"
               MOVE ARGS(2) TO U32M
               CALL STATIC "rm_gum_coverage_region_probability" USING
                   BY VALUE ARGS(1) U32M
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "coverage_region_factor"
               MOVE ARGS(2) TO U32M
               CALL STATIC "rm_gum_coverage_region_factor" USING
                   BY VALUE ARGS(1) U32M
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "coverage_factor"
               CALL STATIC "rm_gum_coverage_factor" USING
                   BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "student_t_cdf"
               CALL STATIC "rm_gum_student_t_cdf" USING
                   BY VALUE ARGS(1) ARGS(2)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "normal_cdf"
               CALL STATIC "rm_gum_normal_cdf" USING BY VALUE ARGS(1)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "normal_quantile"
               CALL STATIC "rm_gum_normal_quantile" USING
                   BY VALUE ARGS(1)
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "type_a_covariance_of_means"
               CALL STATIC "rm_gum_type_a_covariance_of_means" USING
                   BY REFERENCE ARGS(1) BY VALUE L1
                   BY REFERENCE ARGS(P2) BY VALUE L1
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "type_a_correlation"
               CALL STATIC "rm_gum_type_a_correlation" USING
                   BY REFERENCE ARGS(1) BY VALUE L1
                   BY REFERENCE ARGS(P2) BY VALUE L1
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "combined_standard_uncertainty"
               CALL STATIC "rm_gum_combined_standard_uncertainty" USING
                   BY REFERENCE ARGS(1) BY VALUE L1
                   BY REFERENCE ARGS(P2) BY VALUE L1
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "relative_uncertainty_power_model"
               CALL STATIC "rm_gum_relative_uncertainty_power_model"
                   USING
                   BY REFERENCE ARGS(1) BY VALUE 2
                   BY REFERENCE ARGS(3) BY VALUE 2
                   BY REFERENCE ARGS(5) BY VALUE 2
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "uncertainty_contributions"
               CALL STATIC "rm_gum_uncertainty_contributions" USING
                   BY REFERENCE ARGS(1) BY VALUE 2
                   BY REFERENCE ARGS(3) BY VALUE 2
                   BY REFERENCE GOT(1) BY VALUE 2
                   BY REFERENCE GOT(3) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "contribution_shares"
               CALL STATIC "rm_gum_contribution_shares" USING
                   BY REFERENCE ARGS(1) BY VALUE 2
                   BY REFERENCE ARGS(3) BY VALUE 2
                   BY REFERENCE GOT(1) BY VALUE 2
                   BY REFERENCE GOT(3) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "type_a_evaluation"
               MOVE NARGS TO L1
               CALL STATIC "rm_gum_type_a_evaluation" USING
                   BY REFERENCE ARGS(1) BY VALUE L1
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "mc_summary"
               CALL STATIC "rm_gum_mc_summary" USING
                   BY REFERENCE ARGS(1) BY VALUE 7
                   BY VALUE ARGS(8)
                   BY REFERENCE RM-GUM-MC-SUMMARY-VALUES
                   RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
               MOVE RM-MC-MEAN TO GOT(1)
               MOVE RM-MC-STANDARD-UNCERTAINTY TO GOT(2)
               MOVE RM-MC-SYMMETRIC-LOW TO GOT(3)
               MOVE RM-MC-SYMMETRIC-HIGH TO GOT(4)
               MOVE RM-MC-SHORTEST-LOW TO GOT(5)
               MOVE RM-MC-SHORTEST-HIGH TO GOT(6)
             WHEN "uniform_open"
               MOVE ARGS(1) TO BITS
               COMPUTE BITS = BITS * 2048
               CALL STATIC "rm_gum_uniform_open" USING BY VALUE BITS
                   BY REFERENCE GOT(1) RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
             WHEN "coverage_factor_f32"
               PERFORM LOAD-FLOAT-1
               PERFORM LOAD-FLOAT-2
               CALL STATIC "rm_gum_coverage_factor_f32" USING
                   BY VALUE RM-FLOAT-1-DOUBLE RM-FLOAT-2-DOUBLE
                   BY REFERENCE Y32 RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
               CALL STATIC "rmcob_to_double" USING Y32 GOT(1)
             WHEN "type_b_rectangular_f32"
               PERFORM LOAD-FLOAT-1
               CALL STATIC "rm_gum_type_b_rectangular_f32" USING
                   BY VALUE RM-FLOAT-1-DOUBLE
                   BY REFERENCE Y32 RM-GUM-ERROR-DETAIL
                   RETURNING STATUS-CODE
               CALL STATIC "rmcob_to_double" USING Y32 GOT(1)
           END-EVALUATE.

       LOAD-FLOAT-1.
           CALL STATIC "rmcob_to_float" USING ARGS(1) RM-FLOAT-1-VALUE
           MOVE 0 TO RM-FLOAT-1-DOUBLE
           MOVE RM-FLOAT-1-BITS TO RM-FLOAT-1-LOW.

       LOAD-FLOAT-2.
           CALL STATIC "rmcob_to_float" USING ARGS(2) RM-FLOAT-2-VALUE
           MOVE 0 TO RM-FLOAT-2-DOUBLE
           MOVE RM-FLOAT-2-BITS TO RM-FLOAT-2-LOW.

       EXPECT-ERROR.
           ADD 1 TO N-ERROR
           IF STATUS-CODE = 0
               STRING FUNCTION TRIM(ERR-NAME) ": expected an error"
                   DELIMITED BY SIZE INTO LABEL-TEXT
               PERFORM FAIL-PARA
           ELSE
               CALL STATIC "rm_gum_error_kind" USING
                   BY VALUE STATUS-CODE RETURNING KIND
               IF KIND NOT = WANT-KIND
                   STRING FUNCTION TRIM(ERR-NAME) ": wrong kind"
                       DELIMITED BY SIZE INTO LABEL-TEXT
                   PERFORM FAIL-PARA
               END-IF
           END-IF.

       CHECK-ERRORS.
           MOVE RM-GUM-INVALID-INPUT TO WANT-KIND
           MOVE 0 TO RM-DETAIL-SET
           MOVE -7 TO Y
           MOVE 2 TO ARGS(1)
           MOVE "normal_quantile(2)" TO ERR-NAME
           CALL STATIC "rm_gum_normal_quantile" USING BY VALUE ARGS(1)
               BY REFERENCE Y RM-GUM-ERROR-DETAIL RETURNING STATUS-CODE
           PERFORM EXPECT-ERROR
           PERFORM DETAIL-FIELD-TEXT
           IF ERR-FIELD NOT = "p"
               MOVE "wrong argument name" TO LABEL-TEXT
               PERFORM FAIL-PARA
           END-IF
           IF Y NOT = -7
               MOVE "a failed call changed the output" TO LABEL-TEXT
               PERFORM FAIL-PARA
           END-IF
           CALL STATIC "rmcob_nan" USING O
           MOVE "type_b_rectangular(nan)" TO ERR-NAME
           CALL STATIC "rm_gum_type_b_rectangular" USING BY VALUE O
               BY REFERENCE Y RM-GUM-ERROR-DETAIL RETURNING STATUS-CODE
           PERFORM EXPECT-ERROR
           MOVE 1 TO ARGS(1)
           MOVE 2 TO ARGS(2)
           MOVE 1 TO ARGS(3)
           MOVE 1 TO ARGS(4)
           MOVE 1 TO ARGS(5)
           MOVE "combined_standard_uncertainty length" TO ERR-NAME
           CALL STATIC "rm_gum_combined_standard_uncertainty" USING
               BY REFERENCE ARGS(1) BY VALUE 2
               BY REFERENCE ARGS(3) BY VALUE 3
               BY REFERENCE Y RM-GUM-ERROR-DETAIL RETURNING STATUS-CODE
           PERFORM EXPECT-ERROR
           MOVE "combined_standard_uncertainty empty" TO ERR-NAME
           CALL STATIC "rm_gum_combined_standard_uncertainty" USING
               BY REFERENCE ARGS(1) BY VALUE 0
               BY REFERENCE ARGS(3) BY VALUE 0
               BY REFERENCE Y RM-GUM-ERROR-DETAIL RETURNING STATUS-CODE
           PERFORM EXPECT-ERROR
      *> a null pointer gives a status, the process goes on
           MOVE RM-GUM-NULL-POINTER TO WANT-KIND
           MOVE "normal_cdf null output" TO ERR-NAME
           CALL STATIC "rm_gum_normal_cdf" USING BY VALUE ARGS(1)
               BY VALUE NULL-PTR BY VALUE NULL-PTR RETURNING STATUS-CODE
           PERFORM EXPECT-ERROR
      *> the 32-bit form
           MOVE RM-GUM-INVALID-INPUT TO WANT-KIND
           MOVE 1.5 TO ARGS(1)
           MOVE 3.0 TO ARGS(2)
           PERFORM LOAD-FLOAT-1
           PERFORM LOAD-FLOAT-2
           MOVE "coverage_factor 32-bit" TO ERR-NAME
           CALL STATIC "rm_gum_coverage_factor_f32" USING
               BY VALUE RM-FLOAT-1-DOUBLE RM-FLOAT-2-DOUBLE
               BY REFERENCE Y32 RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           PERFORM EXPECT-ERROR
           PERFORM DETAIL-FIELD-TEXT
           IF ERR-FIELD NOT = "p"
               MOVE "32-bit wrong argument name" TO LABEL-TEXT
               PERFORM FAIL-PARA
           END-IF
      *> the static strings
           CALL STATIC "rm_gum_version" RETURNING TEXT-PTR
           SET ADDRESS OF TEXT-IN TO TEXT-PTR
           MOVE SPACES TO TXT
           UNSTRING TEXT-IN DELIMITED BY X"00" INTO TXT
           IF TXT = SPACES
               MOVE "version is empty" TO LABEL-TEXT
               PERFORM FAIL-PARA
           END-IF
           CALL STATIC "rm_gum_error_kind_name" USING BY VALUE 1
               RETURNING TEXT-PTR
           SET ADDRESS OF TEXT-IN TO TEXT-PTR
           MOVE SPACES TO TXT
           UNSTRING TEXT-IN DELIMITED BY X"00" INTO TXT
           IF TXT = SPACES
               MOVE "error kind name is empty" TO LABEL-TEXT
               PERFORM FAIL-PARA
           END-IF
           ADD 2 TO N-ERROR.

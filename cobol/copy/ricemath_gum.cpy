      *> Copybook of ricemath_gum.h: status codes, constants and structures.
      *> C types: double is COMP-2, float is COMP-1, int32_t is BINARY-LONG,
      *> uint32_t is BINARY-LONG UNSIGNED, size_t and uint64_t are BINARY-DOUBLE UNSIGNED.
       78  RM-GUM-OK                   VALUE 0.
       78  RM-GUM-INVALID-INPUT        VALUE 1.
       78  RM-GUM-NO-VALUE             VALUE 2.
       78  RM-GUM-NO-CONVERGENCE       VALUE 3.
       78  RM-GUM-NULL-POINTER         VALUE 4.
       78  RM-GUM-PANIC                VALUE 5.
       78  RM-GUM-UNKNOWN-ERROR        VALUE 6.
       78  RM-GUM-DETAIL-EXPECTED      VALUE 1.
       78  RM-GUM-DETAIL-FOUND         VALUE 2.
       78  RM-GUM-DETAIL-INDEX         VALUE 4.
       78  RM-GUM-DETAIL-EXPECTED-VALUE VALUE 8.
       78  RM-GUM-DETAIL-FOUND-VALUE   VALUE 16.
       78  RM-GUM-DIST-NORMAL          VALUE 0.
       78  RM-GUM-DIST-RECTANGULAR     VALUE 1.
       78  RM-GUM-DIST-TRIANGULAR      VALUE 2.
       78  RM-GUM-DIST-ARCSINE         VALUE 3.
       78  RM-GUM-DIST-STUDENT-T       VALUE 4.
       78  RM-GUM-MAX-INPUTS           VALUE 64.
       78  RM-GUM-RULE-SIMPLE          VALUE 0.
       78  RM-GUM-RULE-GUARD-BAND      VALUE 1.
       78  RM-GUM-RULE-MIN-PROBABILITY VALUE 2.
       78  RM-GUM-SCORE-EN             VALUE 0.
       78  RM-GUM-SCORE-ZETA           VALUE 1.
       78  RM-GUM-SCORE-Z              VALUE 2.
       78  RM-GUM-SCORE-ZPRIME         VALUE 3.

      *> rm_gum_error_detail (208 bytes)
       01  RM-GUM-ERROR-DETAIL.
           05  RM-DETAIL-CODE          BINARY-LONG.
           05  RM-DETAIL-SET           BINARY-LONG UNSIGNED.
           05  RM-DETAIL-EXPECTED      BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-FOUND         BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-INDEX         BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-EXPECTED-VALUE COMP-2.
           05  RM-DETAIL-FOUND-VALUE   COMP-2.
           05  RM-DETAIL-FIELD         PIC X(32).
           05  RM-DETAIL-REASON        PIC X(128).

      *> rm_gum_distribution (32 bytes) and rm_gum_distribution_f32 (16 bytes)
       01  RM-GUM-DISTRIBUTION.
           05  RM-DIST-A               COMP-2.
           05  RM-DIST-B               COMP-2.
           05  RM-DIST-C               COMP-2.
           05  RM-DIST-KIND            BINARY-LONG.
           05  FILLER                  PIC X(4).
       01  RM-GUM-DISTRIBUTION-F32.
           05  RM-DIST32-A             COMP-1.
           05  RM-DIST32-B             COMP-1.
           05  RM-DIST32-C             COMP-1.
           05  RM-DIST32-KIND          BINARY-LONG.

      *> rm_gum_mc_summary_values (48 bytes) and the f32 form (24 bytes)
       01  RM-GUM-MC-SUMMARY-VALUES.
           05  RM-MC-MEAN              COMP-2.
           05  RM-MC-STANDARD-UNCERTAINTY COMP-2.
           05  RM-MC-SYMMETRIC-LOW     COMP-2.
           05  RM-MC-SYMMETRIC-HIGH    COMP-2.
           05  RM-MC-SHORTEST-LOW      COMP-2.
           05  RM-MC-SHORTEST-HIGH     COMP-2.
       01  RM-GUM-MC-SUMMARY-VALUES-F32.
           05  RM-MC32-MEAN            COMP-1.
           05  RM-MC32-STANDARD-UNCERTAINTY COMP-1.
           05  RM-MC32-SYMMETRIC-LOW   COMP-1.
           05  RM-MC32-SYMMETRIC-HIGH  COMP-1.
           05  RM-MC32-SHORTEST-LOW    COMP-1.
           05  RM-MC32-SHORTEST-HIGH   COMP-1.

      *> rm_gum_mc_result (72 bytes) and rm_gum_mc_result_f32 (48 bytes)
       01  RM-GUM-MC-RESULT.
           05  RM-RES-MEAN             COMP-2.
           05  RM-RES-STANDARD-UNCERTAINTY COMP-2.
           05  RM-RES-SYMMETRIC-LOW    COMP-2.
           05  RM-RES-SYMMETRIC-HIGH   COMP-2.
           05  RM-RES-SHORTEST-LOW     COMP-2.
           05  RM-RES-SHORTEST-HIGH    COMP-2.
           05  RM-RES-TRIALS           BINARY-DOUBLE UNSIGNED.
           05  RM-RES-BATCHES          BINARY-DOUBLE UNSIGNED.
           05  RM-RES-NUMERICAL-TOLERANCE COMP-2.
       01  RM-GUM-MC-RESULT-F32.
           05  RM-RES32-MEAN           COMP-1.
           05  RM-RES32-STANDARD-UNCERTAINTY COMP-1.
           05  RM-RES32-SYMMETRIC-LOW  COMP-1.
           05  RM-RES32-SYMMETRIC-HIGH COMP-1.
           05  RM-RES32-SHORTEST-LOW   COMP-1.
           05  RM-RES32-SHORTEST-HIGH  COMP-1.
           05  RM-RES32-TRIALS         BINARY-DOUBLE UNSIGNED.
           05  RM-RES32-BATCHES        BINARY-DOUBLE UNSIGNED.
           05  RM-RES32-NUMERICAL-TOLERANCE COMP-1.
           05  FILLER                  PIC X(4).

      *> float BY VALUE: cobc calls a C function without its prototype, so it widens a
      *> COMP-1 to double. To pass a float, put its bits in the low half of a COMP-2
      *> (little-endian machine, float in the low half of the first SSE or NEON register)
      *> and pass that COMP-2 BY VALUE. Move the float to RM-FLOAT-n, MOVE 0 TO
      *> RM-FLOAT-n-DOUBLE, MOVE RM-FLOAT-n-BITS TO RM-FLOAT-n-LOW, then pass
      *> RM-FLOAT-n-DOUBLE. Use RM-FLOAT-1 for the first float, RM-FLOAT-2 for the second.
       01  RM-FLOAT-1.
           05  RM-FLOAT-1-VALUE        COMP-1.
           05  RM-FLOAT-1-BITS REDEFINES RM-FLOAT-1-VALUE
                                       BINARY-LONG UNSIGNED.
       01  RM-FLOAT-1-ARG.
           05  RM-FLOAT-1-DOUBLE       COMP-2.
           05  RM-FLOAT-1-HALVES REDEFINES RM-FLOAT-1-DOUBLE.
               10  RM-FLOAT-1-LOW      BINARY-LONG UNSIGNED.
               10  RM-FLOAT-1-HIGH     BINARY-LONG UNSIGNED.
       01  RM-FLOAT-2.
           05  RM-FLOAT-2-VALUE        COMP-1.
           05  RM-FLOAT-2-BITS REDEFINES RM-FLOAT-2-VALUE
                                       BINARY-LONG UNSIGNED.
       01  RM-FLOAT-2-ARG.
           05  RM-FLOAT-2-DOUBLE       COMP-2.
           05  RM-FLOAT-2-HALVES REDEFINES RM-FLOAT-2-DOUBLE.
               10  RM-FLOAT-2-LOW      BINARY-LONG UNSIGNED.
               10  RM-FLOAT-2-HIGH     BINARY-LONG UNSIGNED.

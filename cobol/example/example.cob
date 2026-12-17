      *> Example: the 95 % coverage factor, the expanded uncertainty and an error.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath_gum.cpy".
       01  P                           COMP-2 VALUE 0.95.
       01  NU                          COMP-2 VALUE 10.
       01  UC                          COMP-2 VALUE 0.25.
       01  BAD                         COMP-2 VALUE 1.5.
       01  K                           COMP-2.
       01  U                           COMP-2.
       01  STATUS-CODE                 BINARY-LONG.
       01  KIND                        BINARY-LONG.
       01  K-EDIT                      PIC -9.9999.
       01  U-EDIT                      PIC -9.9999.
       01  FIELD-NAME                  PIC X(32).
       PROCEDURE DIVISION.
           CALL STATIC "rm_gum_coverage_factor" USING
               BY VALUE P NU BY REFERENCE K RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE K TO K-EDIT
           DISPLAY "coverage factor k = " K-EDIT
           CALL STATIC "rm_gum_expanded_uncertainty" USING
               BY VALUE UC P NU BY REFERENCE U RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE U TO U-EDIT
           DISPLAY "expanded uncertainty U = " U-EDIT
           CALL STATIC "rm_gum_coverage_factor" USING
               BY VALUE BAD NU BY REFERENCE K RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           CALL STATIC "rm_gum_error_kind" USING BY VALUE STATUS-CODE
               RETURNING KIND
           UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO FIELD-NAME
           DISPLAY "error kind " KIND " (invalid input) in argument "
               FUNCTION TRIM(FIELD-NAME)
           STOP RUN.

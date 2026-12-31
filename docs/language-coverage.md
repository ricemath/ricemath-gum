# Language coverage

Each language folder has the functions of the C header. Some functions are in a language with
another name, or cannot be in a language. This page lists those cases with the reason. The check
`tools/check_language_functions.py` reads this page. The functions that a language does not have
yet are in `tools/language_gaps.txt`; that list only becomes shorter.

| language | function | reason |
| --- | --- | --- |
| ada | conformity_decision | the name is Decision, in the package Ricemath_Gum.Conformity |
| go | gum_validation | the name is NewGumValidation |
| matlab | test_uncertainty_ratio | the name is test_uncertainty_ratio.m; the check skips files that start with test_ |
| cobol | version | a COBOL program calls rm_gum_version with CALL STATIC; the copybooks have no wrapper |
| excel-xll | version | a worksheet function has no use for the library version string |

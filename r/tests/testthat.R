# At most 2 threads in the tests (CRAN rule).
Sys.setenv(OMP_THREAD_LIMIT = "2", OMP_NUM_THREADS = "2", RAYON_NUM_THREADS = "2")
library(testthat)
library(ricemathgum)
test_check("ricemathgum")

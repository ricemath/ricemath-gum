I port normal, sampling and second_order to Ada packages over the Numerics generic.
Erfc is not in Ada: I compute it with a series and a continued fraction in Long_Float.
Shared result helpers are in ricemath_gum-results.ads; tests go in run_tests.adb to stay within 8 new files.
The packages are written. Next: tests with fixture replay in f64 and f32, then the gate.

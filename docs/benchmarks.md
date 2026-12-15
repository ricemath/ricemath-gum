# Batch benchmarks

Measured on 2026-12-14. Processor family: Intel Xeon E5 v4 (Broadwell), x86-64.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25). Detected kernel: `avx2`.
These results use the release profile and the default compiler target settings.
No ARM64 timing was measured.

Run from the repository root on a processor with AVX2 or NEON:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch -- benchmark --ignored --exact --nocapture
```

The program needs no new dependency. It stops if no SIMD kernel is active.
The tests for this table and the README run with:

```sh
nice -n 10 cargo test --offline --locked -j 2 --features simd --bench batch
```

Each time is nanoseconds for one full slice. Lower is better.
Each cell is the median of five samples. Each sample repeats calls for at least 10 ms.
The input repeats positive values from 0.001 to 0.997. Both buffers are allocated before timing.
The buffers are reused. Each method gets one warm-up call.
The scalar loop calls the scalar function for each element and writes the output slice.
The scalar batch uses `force_scalar_kernel(true)`. The SIMD batch uses the detected kernel.
Function pointers and `black_box` keep the calls and outputs in the measurement.
All output lanes are checked against the scalar bits before each method is timed.

| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |
| --- | --- | ---: | ---: | ---: | ---: |
| type_b_rectangular_batch | f32 | 64 | 350.5 | 231.3 | 340.0 |
| type_b_rectangular_batch | f32 | 1000 | 7440.8 | 5173.6 | 4944.0 |
| type_b_rectangular_batch | f32 | 100000 | 490581.1 | 367701.4 | 389871.4 |
| type_b_triangular_batch | f32 | 64 | 566.4 | 381.1 | 364.7 |
| type_b_triangular_batch | f32 | 1000 | 11050.0 | 3039.7 | 4811.4 |
| type_b_triangular_batch | f32 | 100000 | 768581.0 | 516614.7 | 485775.6 |
| type_b_arcsine_batch | f32 | 64 | 554.7 | 390.9 | 232.3 |
| type_b_arcsine_batch | f32 | 1000 | 4188.0 | 3056.5 | 4651.5 |
| type_b_arcsine_batch | f32 | 100000 | 412580.8 | 479432.1 | 509896.9 |
| type_b_degrees_of_freedom_batch | f32 | 64 | 545.4 | 402.0 | 551.7 |
| type_b_degrees_of_freedom_batch | f32 | 1000 | 8140.5 | 6044.5 | 5369.7 |
| type_b_degrees_of_freedom_batch | f32 | 100000 | 941057.9 | 652775.8 | 519497.5 |
| type_b_rectangular_batch | f64 | 64 | 702.4 | 469.8 | 500.2 |
| type_b_rectangular_batch | f64 | 1000 | 9710.8 | 6811.3 | 7072.5 |
| type_b_rectangular_batch | f64 | 100000 | 941264.5 | 648130.5 | 690209.9 |
| type_b_triangular_batch | f64 | 64 | 649.8 | 472.6 | 497.4 |
| type_b_triangular_batch | f64 | 1000 | 8306.2 | 6224.0 | 6119.3 |
| type_b_triangular_batch | f64 | 100000 | 675500.5 | 597775.4 | 492113.9 |
| type_b_arcsine_batch | f64 | 64 | 838.6 | 592.7 | 444.2 |
| type_b_arcsine_batch | f64 | 1000 | 9417.6 | 6529.4 | 6792.5 |
| type_b_arcsine_batch | f64 | 100000 | 953704.3 | 762351.3 | 430439.5 |
| type_b_degrees_of_freedom_batch | f64 | 64 | 600.7 | 384.2 | 498.3 |
| type_b_degrees_of_freedom_batch | f64 | 1000 | 9408.7 | 6645.9 | 8293.4 |
| type_b_degrees_of_freedom_batch | f64 | 100000 | 931862.1 | 673126.6 | 698703.9 |

SIMD gives less gain than expected. It is slower than the scalar batch in several rows.
For 100,000 `f64` rectangular inputs, SIMD took about 6% more time than the scalar batch.
For 100,000 `f64` arcsine inputs, SIMD took about 44% less time.
The batch API still checks each lane and copies each chunk. These costs remain with SIMD.
Short samples, scheduling and processor frequency can affect these times.
The variation between rows is large. These numbers do not promise a gain for another workload.
Repeat the command on the target processor before choosing a kernel for speed.

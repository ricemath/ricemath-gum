package com.ricemath.gum;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicReference;

/** Calls the library from 4 threads at once; each thread must get the exact result and its own errors. */
public final class ThreadsTest {
    private static final int THREADS = 4;
    private static final int ROUNDS = 2000;

    private ThreadsTest() {
    }

    /**
     * Runs the test.
     *
     * @param args none
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(final String[] args) throws InterruptedException {
        final AtomicReference<Throwable> failure = new AtomicReference<>();
        final CountDownLatch start = new CountDownLatch(1);
        final List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < THREADS; t++) {
            final double scale = t + 1;
            final Thread thread = new Thread(() -> {
                try {
                    start.await();
                    for (int i = 0; i < ROUNDS; i++) {
                        // sqrt((3 s)^2 + (4 s)^2) = 5 s for the sensitivity coefficients 3 and 4
                        final double r = Gum.combinedStandardUncertainty(new double[] {3.0, 4.0},
                                new double[] {scale, scale});
                        if (Math.abs(r - 5.0 * scale) > 1e-12 * scale) {
                            throw new AssertionError("thread result " + r + " for scale " + scale);
                        }
                        try {
                            Gum.combinedStandardUncertainty(new double[] {1.0, 2.0}, new double[] {1.0});
                            throw new AssertionError("a length mismatch was accepted");
                        } catch (GumException e) {
                            if (e.kind() != ErrorKind.INVALID_INPUT) {
                                throw new AssertionError("kind " + e.kind());
                            }
                        }
                    }
                } catch (Throwable e) {
                    failure.compareAndSet(null, e);
                }
            });
            threads.add(thread);
            thread.start();
        }
        start.countDown();
        for (Thread thread : threads) {
            thread.join();
        }
        if (failure.get() != null) {
            throw new AssertionError("a thread failed", failure.get());
        }
        System.out.println("ThreadsTest ok");
    }
}

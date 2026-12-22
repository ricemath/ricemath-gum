package com.ricemath.gum;

/** A source of 64 random bits. */
@FunctionalInterface
public interface RandomSource {
    /**
     * Calls the function.
     *
     * @return the next 64 random bits
     */
    long next();
}

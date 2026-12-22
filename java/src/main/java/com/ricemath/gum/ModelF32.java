package com.ricemath.gum;

/** A model with inputs and one output, in single precision. */
@FunctionalInterface
public interface ModelF32 {
    /**
     * Calls the function.
     *
     * @param x the inputs
     * @return the output
     */
    float apply(float[] x);
}

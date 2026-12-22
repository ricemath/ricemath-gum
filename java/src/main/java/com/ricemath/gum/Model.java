package com.ricemath.gum;

/** A model with inputs and one output, in double precision. */
@FunctionalInterface
public interface Model {
    /**
     * Calls the function.
     *
     * @param x the inputs
     * @return the output
     */
    double apply(double[] x);
}

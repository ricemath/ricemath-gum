package com.ricemath.gum;

/** A model on dual or jet coefficients. For the first-derivative functions, x holds pairs of value and derivative and out has one field. For the second-derivative functions, x holds blocks of ten coefficients (1, s, t, s^2, st, t^2, s^3, s^2t, st^2, t^3) and out has nine fields. Double precision. */
@FunctionalInterface
public interface TaylorModel {
    /**
     * Calls the function.
     *
     * @param x the coefficients of the inputs
     * @param out the array that receives the derivative fields
     * @return the value of the model
     */
    double apply(double[] x, double[] out);
}

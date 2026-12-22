package com.ricemath.gum;

/**
 * An input distribution in double precision.
 *
 * @param kind the tag: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 student t
 * @param a normal: mean; rectangular, triangular and arcsine: lower; student t: mean
 * @param b normal: standard deviation; rectangular and arcsine: upper; triangular: mode; student t: scale
 * @param c triangular: upper; student t: degrees of freedom; otherwise ignored
 */
public record Distribution(int kind, double a, double b, double c) {
    /**
     * Makes a normal distribution.
     *
     * @param mean the mean
     * @param standardDeviation the standard deviation
     * @return the distribution
     */
    public static Distribution normal(final double mean, final double standardDeviation) {
        return new Distribution(0, mean, standardDeviation, 0);
    }

    /**
     * Makes a rectangular distribution.
     *
     * @param lower the lower limit
     * @param upper the upper limit
     * @return the distribution
     */
    public static Distribution rectangular(final double lower, final double upper) {
        return new Distribution(1, lower, upper, 0);
    }

    /**
     * Makes a triangular distribution.
     *
     * @param lower the lower limit
     * @param mode the mode
     * @param upper the upper limit
     * @return the distribution
     */
    public static Distribution triangular(final double lower, final double mode, final double upper) {
        return new Distribution(2, lower, mode, upper);
    }

    /**
     * Makes an arcsine distribution.
     *
     * @param lower the lower limit
     * @param upper the upper limit
     * @return the distribution
     */
    public static Distribution arcsine(final double lower, final double upper) {
        return new Distribution(3, lower, upper, 0);
    }

    /**
     * Makes a scaled and shifted student t distribution.
     *
     * @param mean the mean
     * @param scale the scale
     * @param degreesOfFreedom the degrees of freedom
     * @return the distribution
     */
    public static Distribution studentT(final double mean, final double scale, final double degreesOfFreedom) {
        return new Distribution(4, mean, scale, degreesOfFreedom);
    }
}

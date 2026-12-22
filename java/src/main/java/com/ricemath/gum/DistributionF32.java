package com.ricemath.gum;

/**
 * An input distribution in single precision.
 *
 * @param kind the tag: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 student t
 * @param a normal: mean; rectangular, triangular and arcsine: lower; student t: mean
 * @param b normal: standard deviation; rectangular and arcsine: upper; triangular: mode; student t: scale
 * @param c triangular: upper; student t: degrees of freedom; otherwise ignored
 */
public record DistributionF32(int kind, float a, float b, float c) {
    /**
     * Makes a normal distribution.
     *
     * @param mean the mean
     * @param standardDeviation the standard deviation
     * @return the distribution
     */
    public static DistributionF32 normal(final float mean, final float standardDeviation) {
        return new DistributionF32(0, mean, standardDeviation, 0);
    }

    /**
     * Makes a rectangular distribution.
     *
     * @param lower the lower limit
     * @param upper the upper limit
     * @return the distribution
     */
    public static DistributionF32 rectangular(final float lower, final float upper) {
        return new DistributionF32(1, lower, upper, 0);
    }

    /**
     * Makes a triangular distribution.
     *
     * @param lower the lower limit
     * @param mode the mode
     * @param upper the upper limit
     * @return the distribution
     */
    public static DistributionF32 triangular(final float lower, final float mode, final float upper) {
        return new DistributionF32(2, lower, mode, upper);
    }

    /**
     * Makes an arcsine distribution.
     *
     * @param lower the lower limit
     * @param upper the upper limit
     * @return the distribution
     */
    public static DistributionF32 arcsine(final float lower, final float upper) {
        return new DistributionF32(3, lower, upper, 0);
    }

    /**
     * Makes a scaled and shifted student t distribution.
     *
     * @param mean the mean
     * @param scale the scale
     * @param degreesOfFreedom the degrees of freedom
     * @return the distribution
     */
    public static DistributionF32 studentT(final float mean, final float scale, final float degreesOfFreedom) {
        return new DistributionF32(4, mean, scale, degreesOfFreedom);
    }
}

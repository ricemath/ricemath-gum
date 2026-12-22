package com.ricemath.gum;

/**
 * The summary of a Monte Carlo sample in double precision.
 *
 * @param mean the mean
 * @param standardUncertainty the standard uncertainty
 * @param symmetricLow the low end of the probabilistically symmetric interval
 * @param symmetricHigh the high end of the probabilistically symmetric interval
 * @param shortestLow the low end of the shortest interval
 * @param shortestHigh the high end of the shortest interval
 */
public record McSummaryValues(double mean, double standardUncertainty, double symmetricLow, double symmetricHigh,
        double shortestLow, double shortestHigh) {
}

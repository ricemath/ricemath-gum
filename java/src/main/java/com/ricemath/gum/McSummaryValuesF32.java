package com.ricemath.gum;

/**
 * The summary of a Monte Carlo sample in single precision.
 *
 * @param mean the mean
 * @param standardUncertainty the standard uncertainty
 * @param symmetricLow the low end of the probabilistically symmetric interval
 * @param symmetricHigh the high end of the probabilistically symmetric interval
 * @param shortestLow the low end of the shortest interval
 * @param shortestHigh the high end of the shortest interval
 */
public record McSummaryValuesF32(float mean, float standardUncertainty, float symmetricLow, float symmetricHigh,
        float shortestLow, float shortestHigh) {
}

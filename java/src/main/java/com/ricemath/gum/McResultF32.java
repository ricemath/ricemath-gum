package com.ricemath.gum;

/**
 * The result of an adaptive Monte Carlo run in single precision.
 *
 * @param summary the summary of the sample
 * @param trials the number of trials
 * @param batches the number of batches
 * @param numericalTolerance the numerical tolerance that was reached
 */
public record McResultF32(McSummaryValuesF32 summary, long trials, long batches, float numericalTolerance) {
}

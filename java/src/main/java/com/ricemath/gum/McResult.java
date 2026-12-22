package com.ricemath.gum;

/**
 * The result of an adaptive Monte Carlo run in double precision.
 *
 * @param summary the summary of the sample
 * @param trials the number of trials
 * @param batches the number of batches
 * @param numericalTolerance the numerical tolerance that was reached
 */
public record McResult(McSummaryValues summary, long trials, long batches, double numericalTolerance) {
}

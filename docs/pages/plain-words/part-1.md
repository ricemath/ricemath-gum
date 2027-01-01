# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### uncertainty_contributions

**In plain words:** Gives the size of each independent source of uncertainty in a result, along with the combined uncertainty. Use it to see how separate measurement errors affect a calculated result at work.

### contribution_shares

**In plain words:** Tells you each independent source's share of the squared uncertainty in a result. Use it to compare which measurements contribute most to the uncertainty in a laboratory calculation.

### relative_uncertainty_power_model

**In plain words:** Gives the combined uncertainty relative to the size of a result built from products, divisions or powers of independent measurements. Use it when calculating a tank's volume from measured lengths.

### output_covariance

**In plain words:** Finds how uncertainties in shared measurements affect several calculated results and how their errors vary together. Use it when laboratory results depend on the same readings.

### output_correlation

**In plain words:** Tells you how strongly errors in calculated results move together or in opposite directions, without depending on their units. Use it to compare links between laboratory results whose uncertainties are already known together.

### coverage_factor_trapezoidal

**In plain words:** Gives a multiplier for uncertainty to make a central range with a chosen chance of containing the result. Use it for measurement errors that are equally likely near the middle and become steadily less likely toward the limits.

### coverage_probability_trapezoidal

**In plain words:** Tells you the chance that a result falls within a chosen central range. Use it to assess a reported measurement range when errors are equally likely near the middle and become steadily less likely toward the limits.

### coverage_factor_arcsine

**In plain words:** Finds the multiplier for uncertainty that gives a central range with your chosen chance of containing the result. Use it for measurement errors that follow a pattern with more values near the limits than near the middle.

### coverage_region_probability

**In plain words:** Tells you the chance that several results fall together inside a chosen oval or its higher dimensional counterpart. Use it for laboratory results whose joint spread follows a bell shaped pattern.

### coverage_region_factor

**In plain words:** Finds how far to expand an oval, or its higher dimensional counterpart, to cover several results together with your chosen chance. Use it when reporting laboratory results whose joint spread follows a bell shaped pattern.

### monte_carlo_fixed_correlated

**In plain words:** Gives an estimated result, its uncertainty and a range by running a calculation with repeated random inputs that can vary together. Use it when measurement errors follow a bell shaped pattern and you choose the number of trials.

### type_a_evaluation

**In plain words:** Gives the average of repeated readings, their spread and the uncertainty of their average. Use it when you measure the same item repeatedly in a laboratory.

### type_a_covariance_of_means

**In plain words:** Finds how the errors in averages of paired readings vary together, keeping the scale of both measurements. Use it when recording related quantities together during repeated laboratory measurements.

### type_a_correlation

**In plain words:** Tells you how strongly the errors in averages of paired readings move together or in opposite directions, regardless of units. Use it to compare related quantities recorded together during repeated measurements.

### gum_validation

**In plain words:** Checks whether the ends of a calculated uncertainty range agree closely enough with a range from random trials. Use it to check a measurement calculation, comparing ranges with the same chance of containing the result.

### mc_multivariate_summary

**In plain words:** Gives averages and describes how the errors of several results vary together across random trials. Use it to summarize a simulation that records several calculated quantities on each trial.

### mc_coverage_region_factor

**In plain words:** Finds how far to expand an oval, or its higher dimensional counterpart, to enclose a chosen share of random trial results. Use it when a simulation produces several related quantities and you need a range for them together.

### type_b_rectangular

**In plain words:** Gives an uncertainty from a range whose values are all equally likely. Use it when a measurement has known limits and no value inside those limits is more likely than another.

### type_b_triangular

**In plain words:** Gives an uncertainty from a range where values become steadily less likely as they move from the middle toward either limit. Use it when measurement errors near the middle are more likely than errors near the edges.

### type_b_arcsine

**In plain words:** Gives an uncertainty from a range where values cluster near the limits rather than the middle. Use it for a measurement error whose likelihood follows this curved pattern within known bounds.

### type_b_trapezoidal

**In plain words:** Gives an uncertainty from a range where values are equally likely across the middle and become steadily less likely toward either edge. Use it when this flat middle and sloping edges describe your measurement error.

### type_b_curvilinear_trapezoidal

**In plain words:** Gives an uncertainty when values are equally likely within limits whose distance from the middle is itself equally likely across a range. Use it when assessing a measurement error with uncertain bounds.

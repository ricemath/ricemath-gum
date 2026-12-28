// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.gum.kotlin

import com.ricemath.gum.Gum as JavaGum

/** The functions of the library. Each one calls the Java package. */
object Gum {
    /**
     * Returns the version text of the C library.
     * @return the version
     */
    fun version(): String = JavaGum.version()

    /**
     * Returns the low byte of a C status code (dimensionless).
     * @param code the C status code, including any argument position
     * @return the numeric error kind; zero means success
     */
    fun errorKind(code: Int): Int = JavaGum.errorKind(code)

    /**
     * Returns the C name of a status kind, including "ok" for success.
     * @param code the C status code (dimensionless)
     * @return the static C error name, or "unknown" for an unrecognized kind
     */
    fun errorKindName(code: Int): String = JavaGum.errorKindName(code)

    /**
     * Standard normal CDF.
     * @param z the input z
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun normalCdf(z: Double): Double = JavaGum.normalCdf(z)

    /**
     * Standard normal CDF.
     * @param z the input z
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun normalCdf(z: Float): Float = JavaGum.normalCdf(z)

    /**
     * Standard normal quantile.
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun normalQuantile(p: Double): Double = JavaGum.normalQuantile(p)

    /**
     * Standard normal quantile.
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun normalQuantile(p: Float): Float = JavaGum.normalQuantile(p)

    /**
     * Student t CDF.
     * @param t the input t
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun studentTCdf(t: Double, nu: Double): Double = JavaGum.studentTCdf(t, nu)

    /**
     * Student t CDF.
     * @param t the input t
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun studentTCdf(t: Float, nu: Float): Float = JavaGum.studentTCdf(t, nu)

    /**
     * Student t quantile.
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun studentTQuantile(p: Double, nu: Double): Double = JavaGum.studentTQuantile(p, nu)

    /**
     * Student t quantile.
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun studentTQuantile(p: Float, nu: Float): Float = JavaGum.studentTQuantile(p, nu)

    /**
     * Coverage factor.
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageFactor(p: Double, nu: Double): Double = JavaGum.coverageFactor(p, nu)

    /**
     * Coverage factor.
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageFactor(p: Float, nu: Float): Float = JavaGum.coverageFactor(p, nu)

    /**
     * Expanded uncertainty.
     * @param uC the input u c
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun expandedUncertainty(
        uC: Double,
        p: Double,
        nu: Double,
    ): Double =
        JavaGum.expandedUncertainty(uC, p, nu)

    /**
     * Expanded uncertainty.
     * @param uC the input u c
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun expandedUncertainty(
        uC: Float,
        p: Float,
        nu: Float,
    ): Float =
        JavaGum.expandedUncertainty(uC, p, nu)

    /**
     * Coverage probability.
     * @param k the input k
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageProbability(k: Double, nu: Double): Double = JavaGum.coverageProbability(k, nu)

    /**
     * Coverage probability.
     * @param k the input k
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageProbability(k: Float, nu: Float): Float = JavaGum.coverageProbability(k, nu)

    /**
     * Type B degrees of freedom.
     * @param relativeUncertainty the input relative uncertainty
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBDegreesOfFreedom(
        relativeUncertainty: Double,
    ): Double =
        JavaGum.typeBDegreesOfFreedom(relativeUncertainty)

    /**
     * Type B degrees of freedom.
     * @param relativeUncertainty the input relative uncertainty
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBDegreesOfFreedom(
        relativeUncertainty: Float,
    ): Float =
        JavaGum.typeBDegreesOfFreedom(relativeUncertainty)

    /**
     * Combined standard uncertainty.
     * @param c the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun combinedStandardUncertainty(
        c: DoubleArray,
        u: DoubleArray,
    ): Double =
        JavaGum.combinedStandardUncertainty(c, u)

    /**
     * Combined standard uncertainty.
     * @param c the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun combinedStandardUncertainty(
        c: FloatArray,
        u: FloatArray,
    ): Float =
        JavaGum.combinedStandardUncertainty(c, u)

    /**
     * Combined uncertainty with correlations.
     * @param c the values
     * @param u the values
     * @param r the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun combinedStandardUncertaintyCorrelated(
        c: DoubleArray,
        u: DoubleArray,
        r: DoubleArray,
    ): Double =
        JavaGum.combinedStandardUncertaintyCorrelated(c, u, r)

    /**
     * Combined uncertainty with correlations.
     * @param c the values
     * @param u the values
     * @param r the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun combinedStandardUncertaintyCorrelated(
        c: FloatArray,
        u: FloatArray,
        r: FloatArray,
    ): Float =
        JavaGum.combinedStandardUncertaintyCorrelated(c, u, r)

    /**
     * Combined uncertainty with covariances.
     * @param c the values
     * @param v the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun combinedStandardUncertaintyCovariance(
        c: DoubleArray,
        v: DoubleArray,
    ): Double =
        JavaGum.combinedStandardUncertaintyCovariance(c, v)

    /**
     * Combined uncertainty with covariances.
     * @param c the values
     * @param v the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun combinedStandardUncertaintyCovariance(
        c: FloatArray,
        v: FloatArray,
    ): Float =
        JavaGum.combinedStandardUncertaintyCovariance(c, v)

    /**
     * Effective degrees of freedom.
     * @param c the values
     * @param u the values
     * @param nu the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun effectiveDegreesOfFreedom(
        c: DoubleArray,
        u: DoubleArray,
        nu: DoubleArray,
    ): Double =
        JavaGum.effectiveDegreesOfFreedom(c, u, nu)

    /**
     * Effective degrees of freedom.
     * @param c the values
     * @param u the values
     * @param nu the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun effectiveDegreesOfFreedom(
        c: FloatArray,
        u: FloatArray,
        nu: FloatArray,
    ): Float =
        JavaGum.effectiveDegreesOfFreedom(c, u, nu)

    /**
     * Uniform value in the open unit interval.
     * @param bits the random bits
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun uniformOpen(bits: Long): Double = JavaGum.uniformOpen(bits)

    /**
     * Uniform value in the open unit interval.
     * @param bits the random bits
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun uniformOpenF32(bits: Long): Float = JavaGum.uniformOpenF32(bits)

    /**
     * Summarize values, sorting them in place; buffers retain core mutations on error.
     * @param values the buffer; the library writes into it and the call copies it back
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun mcSummary(values: DoubleArray, p: Double): McSummaryValues = JavaGum.mcSummary(values, p)

    /**
     * Summarize values, sorting them in place; buffers retain core mutations on error.
     * @param values the buffer; the library writes into it and the call copies it back
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun mcSummary(values: FloatArray, p: Float): McSummaryValuesF32 = JavaGum.mcSummary(values, p)

    /**
     * Draw one sample; unused distribution fields are ignored.
     * @param distribution the distribution
     * @param rng the source of random bits
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun sample(
        distribution: Distribution,
        rng: RandomSource,
    ): Double =
        JavaGum.sample(distribution, rng)

    /**
     * Draw one sample; unused distribution fields are ignored.
     * @param distribution the distribution
     * @param rng the source of random bits
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun sample(
        distribution: DistributionF32,
        rng: RandomSource,
    ): Float =
        JavaGum.sample(distribution, rng)

    /**
     * Propagate independent inputs through a C model; work buffers retain core mutations on error.
     * @param model the model; it must not keep the array
     * @param inputs the input distributions
     * @param rng the source of random bits
     * @param p the input p
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun monteCarloFixed(
        model: Model,
        inputs: Array<Distribution>,
        rng: RandomSource,
        p: Double,
        values: DoubleArray,
    ): McSummaryValues =
        JavaGum.monteCarloFixed(model, inputs, rng, p, values)

    /**
     * Propagate independent inputs through a C model; work buffers retain core mutations on error.
     * @param model the model; it must not keep the array
     * @param inputs the input distributions
     * @param rng the source of random bits
     * @param p the input p
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun monteCarloFixed(
        model: ModelF32,
        inputs: Array<DistributionF32>,
        rng: RandomSource,
        p: Float,
        values: FloatArray,
    ): McSummaryValuesF32 =
        JavaGum.monteCarloFixed(model, inputs, rng, p, values)

    /**
     * Propagate independent inputs through a C model; work buffers retain core mutations on error.
     * @param model the model; it must not keep the array
     * @param inputs the input distributions
     * @param rng the source of random bits
     * @param p the input p
     * @param significantDigits a count
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun monteCarloAdaptive(
        model: Model,
        inputs: Array<Distribution>,
        rng: RandomSource,
        p: Double,
        significantDigits: Int,
        values: DoubleArray,
    ): McResult =
        JavaGum.monteCarloAdaptive(model, inputs, rng, p, significantDigits, values)

    /**
     * Propagate independent inputs through a C model; work buffers retain core mutations on error.
     * @param model the model; it must not keep the array
     * @param inputs the input distributions
     * @param rng the source of random bits
     * @param p the input p
     * @param significantDigits a count
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun monteCarloAdaptive(
        model: ModelF32,
        inputs: Array<DistributionF32>,
        rng: RandomSource,
        p: Float,
        significantDigits: Int,
        values: FloatArray,
    ): McResultF32 =
        JavaGum.monteCarloAdaptive(model, inputs, rng, p, significantDigits, values)

    /**
     * Evaluate a dual callback for all input sensitivity coefficients.
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param c the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun sensitivityCoefficients(
        model: TaylorModel,
        x: DoubleArray,
        c: DoubleArray,
    ): Double =
        JavaGum.sensitivityCoefficients(model, x, c)

    /**
     * Evaluate a dual callback for all input sensitivity coefficients.
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param c the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun sensitivityCoefficients(
        model: TaylorModelF32,
        x: FloatArray,
        c: FloatArray,
    ): Float =
        JavaGum.sensitivityCoefficients(model, x, c)

    /**
     * Evaluate a jet callback, writing ten derivative fields in Rust field order.
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param i a count or an index
     * @param j a count or an index
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun mixedDerivatives(
        model: TaylorModel,
        x: DoubleArray,
        i: Int,
        j: Int,
    ): Double =
        JavaGum.mixedDerivatives(model, x, i, j)

    /**
     * Evaluate a jet callback, writing ten derivative fields in Rust field order.
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param i a count or an index
     * @param j a count or an index
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun mixedDerivatives(
        model: TaylorModelF32,
        x: FloatArray,
        i: Int,
        j: Int,
    ): Float =
        JavaGum.mixedDerivatives(model, x, i, j)

    /**
     * Coverage factor trapezoidal.
     * @param p the input p
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageFactorTrapezoidal(
        p: Double,
        beta: Double,
    ): Double =
        JavaGum.coverageFactorTrapezoidal(p, beta)

    /**
     * Coverage factor trapezoidal.
     * @param p the input p
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageFactorTrapezoidal(
        p: Float,
        beta: Float,
    ): Float =
        JavaGum.coverageFactorTrapezoidal(p, beta)

    /**
     * Coverage probability trapezoidal.
     * @param k the input k
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageProbabilityTrapezoidal(
        k: Double,
        beta: Double,
    ): Double =
        JavaGum.coverageProbabilityTrapezoidal(k, beta)

    /**
     * Coverage probability trapezoidal.
     * @param k the input k
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageProbabilityTrapezoidal(
        k: Float,
        beta: Float,
    ): Float =
        JavaGum.coverageProbabilityTrapezoidal(k, beta)

    /**
     * Coverage factor arcsine.
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageFactorArcsine(p: Double): Double = JavaGum.coverageFactorArcsine(p)

    /**
     * Coverage factor arcsine.
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageFactorArcsine(p: Float): Float = JavaGum.coverageFactorArcsine(p)

    /**
     * Type b rectangular.
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBRectangular(halfWidth: Double): Double = JavaGum.typeBRectangular(halfWidth)

    /**
     * Type b rectangular.
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBRectangular(halfWidth: Float): Float = JavaGum.typeBRectangular(halfWidth)

    /**
     * Type b triangular.
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBTriangular(halfWidth: Double): Double = JavaGum.typeBTriangular(halfWidth)

    /**
     * Type b triangular.
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBTriangular(halfWidth: Float): Float = JavaGum.typeBTriangular(halfWidth)

    /**
     * Type b arcsine.
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBArcsine(halfWidth: Double): Double = JavaGum.typeBArcsine(halfWidth)

    /**
     * Type b arcsine.
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBArcsine(halfWidth: Float): Float = JavaGum.typeBArcsine(halfWidth)

    /**
     * Type b trapezoidal.
     * @param halfWidth the input half width
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBTrapezoidal(
        halfWidth: Double,
        beta: Double,
    ): Double =
        JavaGum.typeBTrapezoidal(halfWidth, beta)

    /**
     * Type b trapezoidal.
     * @param halfWidth the input half width
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBTrapezoidal(
        halfWidth: Float,
        beta: Float,
    ): Float =
        JavaGum.typeBTrapezoidal(halfWidth, beta)

    /**
     * Type b curvilinear trapezoidal.
     * @param halfWidth the input half width
     * @param d the input d
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBCurvilinearTrapezoidal(
        halfWidth: Double,
        d: Double,
    ): Double =
        JavaGum.typeBCurvilinearTrapezoidal(halfWidth, d)

    /**
     * Type b curvilinear trapezoidal.
     * @param halfWidth the input half width
     * @param d the input d
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeBCurvilinearTrapezoidal(
        halfWidth: Float,
        d: Float,
    ): Float =
        JavaGum.typeBCurvilinearTrapezoidal(halfWidth, d)

    /**
     * Relative uncertainty power model.
     * @param p the values
     * @param x the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun relativeUncertaintyPowerModel(
        p: DoubleArray,
        x: DoubleArray,
        u: DoubleArray,
    ): Double =
        JavaGum.relativeUncertaintyPowerModel(p, x, u)

    /**
     * Relative uncertainty power model.
     * @param p the values
     * @param x the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun relativeUncertaintyPowerModel(
        p: FloatArray,
        x: FloatArray,
        u: FloatArray,
    ): Float =
        JavaGum.relativeUncertaintyPowerModel(p, x, u)

    /**
     * Type a covariance of means.
     * @param x the values
     * @param y the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeACovarianceOfMeans(
        x: DoubleArray,
        y: DoubleArray,
    ): Double =
        JavaGum.typeACovarianceOfMeans(x, y)

    /**
     * Type a covariance of means.
     * @param x the values
     * @param y the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeACovarianceOfMeans(
        x: FloatArray,
        y: FloatArray,
    ): Float =
        JavaGum.typeACovarianceOfMeans(x, y)

    /**
     * Type a correlation.
     * @param x the values
     * @param y the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeACorrelation(x: DoubleArray, y: DoubleArray): Double = JavaGum.typeACorrelation(x, y)

    /**
     * Type a correlation.
     * @param x the values
     * @param y the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeACorrelation(x: FloatArray, y: FloatArray): Float = JavaGum.typeACorrelation(x, y)

    /**
     * Coverage region probability; delegates to the core.
     * @param k the input k
     * @param m a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageRegionProbability(
        k: Double,
        m: Int,
    ): Double =
        JavaGum.coverageRegionProbability(k, m)

    /**
     * Coverage region probability; delegates to the core.
     * @param k the input k
     * @param m a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageRegionProbability(
        k: Float,
        m: Int,
    ): Float =
        JavaGum.coverageRegionProbability(k, m)

    /**
     * Coverage region factor; delegates to the core.
     * @param p the input p
     * @param m a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageRegionFactor(p: Double, m: Int): Double = JavaGum.coverageRegionFactor(p, m)

    /**
     * Coverage region factor; delegates to the core.
     * @param p the input p
     * @param m a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun coverageRegionFactor(p: Float, m: Int): Float = JavaGum.coverageRegionFactor(p, m)

    /**
     * Uncertainty contributions; delegates to the core.
     * @param c the values
     * @param u the values
     * @param contributions the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun uncertaintyContributions(
        c: DoubleArray,
        u: DoubleArray,
        contributions: DoubleArray,
    ): Double =
        JavaGum.uncertaintyContributions(c, u, contributions)

    /**
     * Uncertainty contributions; delegates to the core.
     * @param c the values
     * @param u the values
     * @param contributions the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun uncertaintyContributions(
        c: FloatArray,
        u: FloatArray,
        contributions: FloatArray,
    ): Float =
        JavaGum.uncertaintyContributions(c, u, contributions)

    /**
     * Contribution shares; delegates to the core.
     * @param c the values
     * @param u the values
     * @param contributions the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun contributionShares(
        c: DoubleArray,
        u: DoubleArray,
        contributions: DoubleArray,
    ): Double =
        JavaGum.contributionShares(c, u, contributions)

    /**
     * Contribution shares; delegates to the core.
     * @param c the values
     * @param u the values
     * @param contributions the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun contributionShares(
        c: FloatArray,
        u: FloatArray,
        contributions: FloatArray,
    ): Float =
        JavaGum.contributionShares(c, u, contributions)

    /**
     * Output covariance; delegates to the core.
     * @param c the values
     * @param m a count or an index
     * @param v the values
     * @param covariance the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun outputCovariance(
        c: DoubleArray,
        m: Int,
        v: DoubleArray,
        covariance: DoubleArray,
    ): Int =
        JavaGum.outputCovariance(c, m, v, covariance)

    /**
     * Output covariance; delegates to the core.
     * @param c the values
     * @param m a count or an index
     * @param v the values
     * @param covariance the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun outputCovariance(
        c: FloatArray,
        m: Int,
        v: FloatArray,
        covariance: FloatArray,
    ): Int =
        JavaGum.outputCovariance(c, m, v, covariance)

    /**
     * Output correlation; delegates to the core.
     * @param uY the values
     * @param m a count or an index
     * @param correlation the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun outputCorrelation(
        uY: DoubleArray,
        m: Int,
        correlation: DoubleArray,
    ): Int =
        JavaGum.outputCorrelation(uY, m, correlation)

    /**
     * Output correlation; delegates to the core.
     * @param uY the values
     * @param m a count or an index
     * @param correlation the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun outputCorrelation(
        uY: FloatArray,
        m: Int,
        correlation: FloatArray,
    ): Int =
        JavaGum.outputCorrelation(uY, m, correlation)

    /**
     * Type a evaluation; delegates to the core.
     * @param values the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeAEvaluation(values: DoubleArray): Double = JavaGum.typeAEvaluation(values)

    /**
     * Type a evaluation; delegates to the core.
     * @param values the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun typeAEvaluation(values: FloatArray): Float = JavaGum.typeAEvaluation(values)

    /**
     * Gum validation; delegates to the core.
     * @param y the input y
     * @param uExpanded the input u expanded
     * @param low the input low
     * @param high the input high
     * @param uMc the input u mc
     * @param significantDigits a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun gumValidation(
        y: Double,
        uExpanded: Double,
        low: Double,
        high: Double,
        uMc: Double,
        significantDigits: Int,
    ): Double =
        JavaGum.gumValidation(y, uExpanded, low, high, uMc, significantDigits)

    /**
     * Gum validation; delegates to the core.
     * @param y the input y
     * @param uExpanded the input u expanded
     * @param low the input low
     * @param high the input high
     * @param uMc the input u mc
     * @param significantDigits a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun gumValidation(
        y: Float,
        uExpanded: Float,
        low: Float,
        high: Float,
        uMc: Float,
        significantDigits: Int,
    ): Float =
        JavaGum.gumValidation(y, uExpanded, low, high, uMc, significantDigits)

    /**
     * Mc multivariate summary; delegates to the core.
     * @param values the values
     * @param m a count or an index
     * @param estimate the buffer; the library writes into it and the call copies it back
     * @param covariance the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun mcMultivariateSummary(
        values: DoubleArray,
        m: Int,
        estimate: DoubleArray,
        covariance: DoubleArray,
    ): Int =
        JavaGum.mcMultivariateSummary(values, m, estimate, covariance)

    /**
     * Mc multivariate summary; delegates to the core.
     * @param values the values
     * @param m a count or an index
     * @param estimate the buffer; the library writes into it and the call copies it back
     * @param covariance the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun mcMultivariateSummary(
        values: FloatArray,
        m: Int,
        estimate: FloatArray,
        covariance: FloatArray,
    ): Int =
        JavaGum.mcMultivariateSummary(values, m, estimate, covariance)

    /**
     * Mc coverage region factor; delegates to the core.
     * @param values the values
     * @param m a count or an index
     * @param estimate the values
     * @param covariance the values
     * @param p the input p
     * @param work the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun mcCoverageRegionFactor(
        values: DoubleArray,
        m: Int,
        estimate: DoubleArray,
        covariance: DoubleArray,
        p: Double,
        work: DoubleArray,
    ): Double =
        JavaGum.mcCoverageRegionFactor(values, m, estimate, covariance, p, work)

    /**
     * Mc coverage region factor; delegates to the core.
     * @param values the values
     * @param m a count or an index
     * @param estimate the values
     * @param covariance the values
     * @param p the input p
     * @param work the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun mcCoverageRegionFactor(
        values: FloatArray,
        m: Int,
        estimate: FloatArray,
        covariance: FloatArray,
        p: Float,
        work: FloatArray,
    ): Float =
        JavaGum.mcCoverageRegionFactor(values, m, estimate, covariance, p, work)

    /**
     * Second order standard uncertainty; delegates to the core.
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun secondOrderStandardUncertainty(
        model: TaylorModel,
        x: DoubleArray,
        u: DoubleArray,
    ): Double =
        JavaGum.secondOrderStandardUncertainty(model, x, u)

    /**
     * Second order standard uncertainty; delegates to the core.
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun secondOrderStandardUncertainty(
        model: TaylorModelF32,
        x: FloatArray,
        u: FloatArray,
    ): Float =
        JavaGum.secondOrderStandardUncertainty(model, x, u)

    /**
     * Uncertainty budget; delegates to the core.
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param u the values
     * @param nu the values
     * @param r the values
     * @param p the input p
     * @param c the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun uncertaintyBudget(
        model: TaylorModel,
        x: DoubleArray,
        u: DoubleArray,
        nu: DoubleArray,
        r: DoubleArray,
        p: Double,
        c: DoubleArray,
    ): Double =
        JavaGum.uncertaintyBudget(model, x, u, nu, r, p, c)

    /**
     * Uncertainty budget; delegates to the core.
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param u the values
     * @param nu the values
     * @param r the values
     * @param p the input p
     * @param c the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun uncertaintyBudget(
        model: TaylorModelF32,
        x: FloatArray,
        u: FloatArray,
        nu: FloatArray,
        r: FloatArray,
        p: Float,
        c: FloatArray,
    ): Float =
        JavaGum.uncertaintyBudget(model, x, u, nu, r, p, c)

    /**
     * Monte carlo fixed correlated; delegates to the core.
     * @param model the model; it must not keep the array
     * @param mean the values
     * @param v the values
     * @param rng the source of random bits
     * @param p the input p
     * @param work the buffer; the library writes into it and the call copies it back
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun monteCarloFixedCorrelated(
        model: Model,
        mean: DoubleArray,
        v: DoubleArray,
        rng: RandomSource,
        p: Double,
        work: DoubleArray,
        values: DoubleArray,
    ): McSummaryValues =
        JavaGum.monteCarloFixedCorrelated(model, mean, v, rng, p, work, values)

    /**
     * Monte carlo fixed correlated; delegates to the core.
     * @param model the model; it must not keep the array
     * @param mean the values
     * @param v the values
     * @param rng the source of random bits
     * @param p the input p
     * @param work the buffer; the library writes into it and the call copies it back
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    fun monteCarloFixedCorrelated(
        model: ModelF32,
        mean: FloatArray,
        v: FloatArray,
        rng: RandomSource,
        p: Float,
        work: FloatArray,
        values: FloatArray,
    ): McSummaryValuesF32 =
        JavaGum.monteCarloFixedCorrelated(model, mean, v, rng, p, work, values)

    /**
     * Probability that the true value is inside the tolerance.
     */
    fun conformityProbability(
        y: Double,
        u: Double,
        nu: Double,
        lower: Double? = null,
        upper: Double? = null,
    ): Double =
        JavaGum.conformityProbability(y, u, nu, lower, upper)

    /**
     * Probability that the true value is inside the tolerance.
     */
    fun conformityProbability(
        y: Float,
        u: Float,
        nu: Float,
        lower: Float? = null,
        upper: Float? = null,
    ): Float =
        JavaGum.conformityProbability(y, u, nu, lower, upper)

    /**
     * Probability that the true value is outside the tolerance.
     */
    fun nonconformanceProbability(
        y: Double,
        u: Double,
        nu: Double,
        lower: Double? = null,
        upper: Double? = null,
    ): Double =
        JavaGum.nonconformanceProbability(y, u, nu, lower, upper)

    /**
     * Probability that the true value is outside the tolerance.
     */
    fun nonconformanceProbability(
        y: Float,
        u: Float,
        nu: Float,
        lower: Float? = null,
        upper: Float? = null,
    ): Float =
        JavaGum.nonconformanceProbability(y, u, nu, lower, upper)

    /**
     * Acceptance limits for a minimum conformity probability.
     */
    fun acceptanceLimits(
        lower: Double,
        upper: Double,
        u: Double,
        minProbability: Double,
    ): DoubleArray =
        JavaGum.acceptanceLimits(lower, upper, u, minProbability)

    /**
     * Acceptance limits for a minimum conformity probability.
     */
    fun acceptanceLimits(
        lower: Float,
        upper: Float,
        u: Float,
        minProbability: Float,
    ): FloatArray =
        JavaGum.acceptanceLimits(lower, upper, u, minProbability)

    /**
     * Simple guard band width.
     */
    fun guardBandSimple(
        expandedUncertainty: Double,
        multiplier: Double,
    ): Double =
        JavaGum.guardBandSimple(expandedUncertainty, multiplier)

    /**
     * Simple guard band width.
     */
    fun guardBandSimple(
        expandedUncertainty: Float,
        multiplier: Float,
    ): Float =
        JavaGum.guardBandSimple(expandedUncertainty, multiplier)

    /**
     * Acceptance limits from a guard band.
     */
    fun acceptanceLimitsGuarded(
        lower: Double,
        upper: Double,
        w: Double,
    ): DoubleArray =
        JavaGum.acceptanceLimitsGuarded(lower, upper, w)

    /**
     * Acceptance limits from a guard band.
     */
    fun acceptanceLimitsGuarded(
        lower: Float,
        upper: Float,
        w: Float,
    ): FloatArray =
        JavaGum.acceptanceLimitsGuarded(lower, upper, w)

    /**
     * Conformity decision under a decision rule.
     */
    fun conformityDecision(
        y: Double,
        u: Double,
        lower: Double? = null,
        upper: Double? = null,
        rule: JavaGum.Rule,
        parameter: Double,
    ): JavaGum.ConformityDecision =
        JavaGum.conformityDecision(y, u, lower, upper, rule, parameter)

    /**
     * Conformity decision under a decision rule.
     */
    fun conformityDecision(
        y: Float,
        u: Float,
        lower: Float? = null,
        upper: Float? = null,
        rule: JavaGum.Rule,
        parameter: Float,
    ): JavaGum.ConformityDecisionF32 =
        JavaGum.conformityDecision(y, u, lower, upper, rule, parameter)

    /**
     * Measurement capability index.
     */
    fun measurementCapabilityIndex(
        lower: Double,
        upper: Double,
        u: Double,
    ): Double =
        JavaGum.measurementCapabilityIndex(lower, upper, u)

    /**
     * Measurement capability index.
     */
    fun measurementCapabilityIndex(
        lower: Float,
        upper: Float,
        u: Float,
    ): Float =
        JavaGum.measurementCapabilityIndex(lower, upper, u)

    /**
     * Test uncertainty ratio.
     */
    fun testUncertaintyRatio(
        lower: Double,
        upper: Double,
        expandedUncertainty: Double,
    ): Double =
        JavaGum.testUncertaintyRatio(lower, upper, expandedUncertainty)

    /**
     * Test uncertainty ratio.
     */
    fun testUncertaintyRatio(
        lower: Float,
        upper: Float,
        expandedUncertainty: Float,
    ): Float =
        JavaGum.testUncertaintyRatio(lower, upper, expandedUncertainty)

    /**
     * Consumer risk.
     */
    fun consumerRisk(
        y0: Double,
        u0: Double,
        lower: Double? = null,
        upper: Double? = null,
        aLower: Double? = null,
        aUpper: Double? = null,
        uM: Double,
    ): Double =
        JavaGum.consumerRisk(y0, u0, lower, upper, aLower, aUpper, uM)

    /**
     * Consumer risk.
     */
    fun consumerRisk(
        y0: Float,
        u0: Float,
        lower: Float? = null,
        upper: Float? = null,
        aLower: Float? = null,
        aUpper: Float? = null,
        uM: Float,
    ): Float =
        JavaGum.consumerRisk(y0, u0, lower, upper, aLower, aUpper, uM)

    /**
     * Producer risk.
     */
    fun producerRisk(
        y0: Double,
        u0: Double,
        lower: Double? = null,
        upper: Double? = null,
        aLower: Double? = null,
        aUpper: Double? = null,
        uM: Double,
    ): Double =
        JavaGum.producerRisk(y0, u0, lower, upper, aLower, aUpper, uM)

    /**
     * Producer risk.
     */
    fun producerRisk(
        y0: Float,
        u0: Float,
        lower: Float? = null,
        upper: Float? = null,
        aLower: Float? = null,
        aUpper: Float? = null,
        uM: Float,
    ): Float =
        JavaGum.producerRisk(y0, u0, lower, upper, aLower, aUpper, uM)

    /**
     * En number from expanded uncertainties.
     */
    fun enNumber(
        x: Double,
        expandedUX: Double,
        xRef: Double,
        expandedURef: Double,
    ): Double =
        JavaGum.enNumber(x, expandedUX, xRef, expandedURef)

    /**
     * En number from expanded uncertainties.
     */
    fun enNumber(
        x: Float,
        expandedUX: Float,
        xRef: Float,
        expandedURef: Float,
    ): Float =
        JavaGum.enNumber(x, expandedUX, xRef, expandedURef)

    /**
     * Zeta score.
     */
    fun zetaScore(
        x: Double,
        uX: Double,
        xRef: Double,
        uRef: Double,
    ): Double =
        JavaGum.zetaScore(x, uX, xRef, uRef)

    /**
     * Zeta score.
     */
    fun zetaScore(
        x: Float,
        uX: Float,
        xRef: Float,
        uRef: Float,
    ): Float =
        JavaGum.zetaScore(x, uX, xRef, uRef)

    /**
     * Z score.
     */
    fun zScore(
        x: Double,
        assigned: Double,
        sigmaPt: Double,
    ): Double =
        JavaGum.zScore(x, assigned, sigmaPt)

    /**
     * Z score.
     */
    fun zScore(
        x: Float,
        assigned: Float,
        sigmaPt: Float,
    ): Float =
        JavaGum.zScore(x, assigned, sigmaPt)

    /**
     * Z prime score.
     */
    fun zPrimeScore(
        x: Double,
        assigned: Double,
        sigmaPt: Double,
        uAssigned: Double,
    ): Double =
        JavaGum.zPrimeScore(x, assigned, sigmaPt, uAssigned)

    /**
     * Z prime score.
     */
    fun zPrimeScore(
        x: Float,
        assigned: Float,
        sigmaPt: Float,
        uAssigned: Float,
    ): Float =
        JavaGum.zPrimeScore(x, assigned, sigmaPt, uAssigned)

    /**
     * Class of a score.
     */
    fun scoreClass(
        score: Double,
        kind: JavaGum.Kind,
    ): JavaGum.ScoreClass =
        JavaGum.scoreClass(score, kind)

    /**
     * Class of a score.
     */
    fun scoreClass(
        score: Float,
        kind: JavaGum.Kind,
    ): JavaGum.ScoreClass =
        JavaGum.scoreClass(score, kind)

    /**
     * Degree of equivalence: d, u_d and 2 u_d.
     */
    fun degreeOfEquivalence(
        x: Double,
        uX: Double,
        xRef: Double,
        uRef: Double,
        covariance: Double,
    ): DoubleArray =
        JavaGum.degreeOfEquivalence(x, uX, xRef, uRef, covariance)

    /**
     * Degree of equivalence: d, u_d and 2 u_d.
     */
    fun degreeOfEquivalence(
        x: Float,
        uX: Float,
        xRef: Float,
        uRef: Float,
        covariance: Float,
    ): FloatArray =
        JavaGum.degreeOfEquivalence(x, uX, xRef, uRef, covariance)

    /**
     * Pairwise degree of equivalence: d, u_d and 2 u_d.
     */
    fun pairwiseDegreeOfEquivalence(
        xI: Double,
        uI: Double,
        xJ: Double,
        uJ: Double,
    ): DoubleArray =
        JavaGum.pairwiseDegreeOfEquivalence(xI, uI, xJ, uJ)

    /**
     * Pairwise degree of equivalence: d, u_d and 2 u_d.
     */
    fun pairwiseDegreeOfEquivalence(
        xI: Float,
        uI: Float,
        xJ: Float,
        uJ: Float,
    ): FloatArray =
        JavaGum.pairwiseDegreeOfEquivalence(xI, uI, xJ, uJ)

    /**
     * Degree of equivalence to the weighted mean: d, u_d and 2 u_d.
     */
    fun degreeOfEquivalenceToWeightedMean(
        values: DoubleArray,
        uncertainties: DoubleArray,
        i: Long,
    ): DoubleArray =
        JavaGum.degreeOfEquivalenceToWeightedMean(values, uncertainties, i)

    /**
     * Degree of equivalence to the weighted mean: d, u_d and 2 u_d.
     */
    fun degreeOfEquivalenceToWeightedMean(
        values: FloatArray,
        uncertainties: FloatArray,
        i: Long,
    ): FloatArray =
        JavaGum.degreeOfEquivalenceToWeightedMean(values, uncertainties, i)

    /**
     * Consistency chi square: chi square, degrees of freedom and p.
     */
    fun consistencyChiSquare(
        values: DoubleArray,
        uncertainties: DoubleArray,
    ): DoubleArray =
        JavaGum.consistencyChiSquare(values, uncertainties)

    /**
     * Consistency chi square: chi square, degrees of freedom and p.
     */
    fun consistencyChiSquare(
        values: FloatArray,
        uncertainties: FloatArray,
    ): FloatArray =
        JavaGum.consistencyChiSquare(values, uncertainties)

    /**
     * DerSimonian-Laird consensus: mean, its uncertainty and tau squared.
     */
    fun consensusDersimonianLaird(
        values: DoubleArray,
        uncertainties: DoubleArray,
    ): DoubleArray =
        JavaGum.consensusDersimonianLaird(values, uncertainties)

    /**
     * DerSimonian-Laird consensus: mean, its uncertainty and tau squared.
     */
    fun consensusDersimonianLaird(
        values: FloatArray,
        uncertainties: FloatArray,
    ): FloatArray =
        JavaGum.consensusDersimonianLaird(values, uncertainties)

    /**
     * Mandel-Paule consensus: mean, its uncertainty and tau squared.
     */
    fun consensusMandelPaule(
        values: DoubleArray,
        uncertainties: DoubleArray,
    ): DoubleArray =
        JavaGum.consensusMandelPaule(values, uncertainties)

    /**
     * Mandel-Paule consensus: mean, its uncertainty and tau squared.
     */
    fun consensusMandelPaule(
        values: FloatArray,
        uncertainties: FloatArray,
    ): FloatArray =
        JavaGum.consensusMandelPaule(values, uncertainties)
}

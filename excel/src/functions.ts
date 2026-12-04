import { GumError, STATUS } from "../../wasm/js/gum.js";
import { call, engine } from "./engine.ts";

/**
 * Combined standard uncertainty of independent inputs.
 * @customfunction COMBINED_STANDARD_UNCERTAINTY
 * @param c Nonempty finite sensitivities, output unit per input unit, row by row.
 * @param u Finite standard uncertainties >= 0 in input units, same length as c.
 * @returns Combined standard uncertainty in output units.
 */
export function combined_standard_uncertainty(c: number[][], u: number[][]): number {
  return call(() => engine().f64.combinedStandardUncertainty(c.flat(), u.flat()));
}

/**
 * Combined standard uncertainty with input correlations.
 * @customfunction COMBINED_STANDARD_UNCERTAINTY_CORRELATED
 * @param c Nonempty finite sensitivities, output unit per input unit, row by row.
 * @param u Finite standard uncertainties >= 0 in input units, same length as c.
 * @param r Unitless n by n symmetric correlations in [-1, 1], diagonal 1, row by row.
 * @returns Combined standard uncertainty in output units.
 */
export function combined_standard_uncertainty_correlated(
  c: number[][],
  u: number[][],
  r: number[][],
): number {
  return call(() =>
    engine().f64.combinedStandardUncertaintyCorrelated(c.flat(), u.flat(), r.flat()),
  );
}

/**
 * Combined standard uncertainty from input covariances.
 * @customfunction COMBINED_STANDARD_UNCERTAINTY_COVARIANCE
 * @param c Nonempty finite sensitivities, output unit per input unit, row by row.
 * @param v Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row.
 * @returns Combined standard uncertainty in output units.
 */
export function combined_standard_uncertainty_covariance(c: number[][], v: number[][]): number {
  return call(() => engine().f64.combinedStandardUncertaintyCovariance(c.flat(), v.flat()));
}

/**
 * Output covariance matrix from shared inputs.
 * @customfunction OUTPUT_COVARIANCE
 * @param c Nonempty finite m by n sensitivities in output unit per input unit, row by row.
 * @param m Unitless integer output count from 1 through 4294967295.
 * @param v Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row.
 * @returns The m by m output covariances in output-unit products, row by row as a column.
 */
export function output_covariance(c: number[][], m: number, v: number[][]): number[][] {
  return call(() => {
    if (!Number.isInteger(m) || m < 1 || m > 0xffffffff) {
      throw new GumError(
        STATUS.INVALID_INPUT,
        "invalid_input",
        "m",
        "must be an integer from 1 through 4294967295",
      );
    }
    return engine()
      .f64.outputCovariance(m, c.flat(), v.flat())
      .map((value): number[] => [value]);
  });
}

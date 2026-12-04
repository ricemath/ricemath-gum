function result = mc_coverage_region_factor(varargin)
% MC_COVERAGE_REGION_FACTOR Mc coverage region factor.
% Usage: result = ricemath.gum.mc_coverage_region_factor(values, m, estimate, covariance, p)
% Input values: real array (dimensionless); scalar expansion supported.
% Input m: real array (dimensionless); scalar expansion supported.
% Input estimate: real array (dimensionless); scalar expansion supported.
% Input covariance: real array (dimensionless); scalar expansion supported.
% Input p: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('mc_coverage_region_factor', 1, varargin{:});
end

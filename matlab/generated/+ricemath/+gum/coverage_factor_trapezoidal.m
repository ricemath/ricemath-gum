function result = coverage_factor_trapezoidal(varargin)
% COVERAGE_FACTOR_TRAPEZOIDAL Coverage factor trapezoidal.
% Usage: result = ricemath.gum.coverage_factor_trapezoidal(p, beta)
% Input p: real array (dimensionless); scalar expansion supported.
% Input beta: real array (dimensionless); scalar expansion supported.
% Output precision: single if any numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('coverage_factor_trapezoidal', 0, varargin{:});
end

function [result, err] = coverage_factor_trapezoidal(varargin)
% COVERAGE_FACTOR_TRAPEZOIDAL Coverage factor trapezoidal.
% Usage: result = ricemath.gum.coverage_factor_trapezoidal(p, beta)
% Input p: real array (dimensionless); scalar expansion supported.
% Input beta: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('coverage_factor_trapezoidal', 0, varargin{:});
    else
        result = ricemath_gum_call('coverage_factor_trapezoidal', 0, varargin{:});
    end
end

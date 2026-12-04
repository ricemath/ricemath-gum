function [result, err] = coverage_probability_trapezoidal(varargin)
% COVERAGE_PROBABILITY_TRAPEZOIDAL Coverage probability trapezoidal.
% Usage: result = ricemath.gum.coverage_probability_trapezoidal(k, beta)
% Input k: real array (dimensionless); scalar expansion supported.
% Input beta: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('coverage_probability_trapezoidal', 0, varargin{:});
    else
        result = ricemath_gum_call('coverage_probability_trapezoidal', 0, varargin{:});
    end
end

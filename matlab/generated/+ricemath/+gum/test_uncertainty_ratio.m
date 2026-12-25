function [result, err] = test_uncertainty_ratio(varargin)
% TEST_UNCERTAINTY_RATIO Test uncertainty ratio.
% Usage: result = ricemath.gum.test_uncertainty_ratio(lower, upper, expanded_uncertainty)
% Input lower: real array (dimensionless); scalar expansion supported.
% Input upper: real array (dimensionless); scalar expansion supported.
% Input expanded_uncertainty: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('test_uncertainty_ratio', 0, varargin{:});
    else
        result = ricemath_gum_call('test_uncertainty_ratio', 0, varargin{:});
    end
end

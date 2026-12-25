function [result, err] = nonconformance_probability(varargin)
% NONCONFORMANCE_PROBABILITY Nonconformance probability.
% Usage: result = ricemath.gum.nonconformance_probability(y, u, nu, lower, upper)
% Input y: real array (dimensionless); scalar expansion supported.
% Input u: real array (dimensionless); scalar expansion supported.
% Input nu: real array (dimensionless); scalar expansion supported.
% Input lower: real array (dimensionless); scalar expansion supported.
% Input upper: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('nonconformance_probability', 0, varargin{:});
    else
        result = ricemath_gum_call('nonconformance_probability', 0, varargin{:});
    end
end

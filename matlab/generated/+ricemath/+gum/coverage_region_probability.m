function [result, err] = coverage_region_probability(varargin)
% COVERAGE_REGION_PROBABILITY Coverage region probability.
% Usage: result = ricemath.gum.coverage_region_probability(k, m)
% Input k: real array (dimensionless); scalar expansion supported.
% Input m: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('coverage_region_probability', 0, varargin{:});
    else
        result = ricemath_gum_call('coverage_region_probability', 0, varargin{:});
    end
end

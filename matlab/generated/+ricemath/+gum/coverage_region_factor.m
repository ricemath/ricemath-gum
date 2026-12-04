function [result, err] = coverage_region_factor(varargin)
% COVERAGE_REGION_FACTOR Coverage region factor.
% Usage: result = ricemath.gum.coverage_region_factor(p, m)
% Input p: real array (dimensionless); scalar expansion supported.
% Input m: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('coverage_region_factor', 0, varargin{:});
    else
        result = ricemath_gum_call('coverage_region_factor', 0, varargin{:});
    end
end

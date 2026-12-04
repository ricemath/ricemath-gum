function result = coverage_probability(varargin)
% COVERAGE_PROBABILITY Coverage probability.
% Usage: result = ricemath.gum.coverage_probability(k, nu)
% Input k: real array (dimensionless); scalar expansion supported.
% Input nu: real array (dimensionless); scalar expansion supported.
% Output precision: single if any numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('coverage_probability', 0, varargin{:});
end

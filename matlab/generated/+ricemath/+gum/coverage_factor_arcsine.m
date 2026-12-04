function result = coverage_factor_arcsine(varargin)
% COVERAGE_FACTOR_ARCSINE Coverage factor arcsine.
% Usage: result = ricemath.gum.coverage_factor_arcsine(p)
% Input p: real array (dimensionless); scalar expansion supported.
% Output precision: single if any numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('coverage_factor_arcsine', 0, varargin{:});
end

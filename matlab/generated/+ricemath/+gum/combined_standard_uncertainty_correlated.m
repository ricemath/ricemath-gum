function result = combined_standard_uncertainty_correlated(varargin)
% COMBINED_STANDARD_UNCERTAINTY_CORRELATED Combined standard uncertainty correlated.
% Usage: result = ricemath.gum.combined_standard_uncertainty_correlated(c, u, r)
% Input c: real array (dimensionless); scalar expansion supported.
% Input u: real array (dimensionless); scalar expansion supported.
% Input r: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('combined_standard_uncertainty_correlated', 1, varargin{:});
end

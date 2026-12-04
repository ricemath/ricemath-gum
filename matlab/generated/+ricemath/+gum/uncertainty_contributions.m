function result = uncertainty_contributions(varargin)
% UNCERTAINTY_CONTRIBUTIONS Uncertainty contributions.
% Usage: result = ricemath.gum.uncertainty_contributions(c, u)
% Input c: real array (dimensionless); scalar expansion supported.
% Input u: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('uncertainty_contributions', 1, varargin{:});
end

function result = monte_carlo_fixed_correlated(varargin)
% MONTE_CARLO_FIXED_CORRELATED Monte carlo fixed correlated.
% Usage: result = ricemath.gum.monte_carlo_fixed_correlated(model, mean, v, rng, p, values)
% Input model: real array (dimensionless); scalar expansion supported.
% Input mean: real array (dimensionless); scalar expansion supported.
% Input v: real array (dimensionless); scalar expansion supported.
% Input rng: real array (dimensionless); scalar expansion supported.
% Input p: real array (dimensionless); scalar expansion supported.
% Input values: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('monte_carlo_fixed_correlated', 1, varargin{:});
end

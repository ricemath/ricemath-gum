function result = monte_carlo_fixed(varargin)
% MONTE_CARLO_FIXED Monte carlo fixed.
% Usage: result = ricemath.gum.monte_carlo_fixed(model, inputs, rng, p, values)
% Input model: real array (dimensionless); scalar expansion supported.
% Input inputs: real array (dimensionless); scalar expansion supported.
% Input rng: real array (dimensionless); scalar expansion supported.
% Input p: real array (dimensionless); scalar expansion supported.
% Input values: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('monte_carlo_fixed', 1, varargin{:});
end

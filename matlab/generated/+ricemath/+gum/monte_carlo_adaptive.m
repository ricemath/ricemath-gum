function result = monte_carlo_adaptive(varargin)
% MONTE_CARLO_ADAPTIVE Monte carlo adaptive.
% Usage: result = ricemath.gum.monte_carlo_adaptive(model, inputs, rng, p, significant_digits, values)
% Input model: real array (dimensionless); scalar expansion supported.
% Input inputs: real array (dimensionless); scalar expansion supported.
% Input rng: real array (dimensionless); scalar expansion supported.
% Input p: real array (dimensionless); scalar expansion supported.
% Input significant_digits: real array (dimensionless); scalar expansion supported.
% Input values: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('monte_carlo_adaptive', 1, varargin{:});
end

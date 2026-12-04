function result = uncertainty_budget(varargin)
% UNCERTAINTY_BUDGET Uncertainty budget.
% Usage: result = ricemath.gum.uncertainty_budget(model, x, u, nu, r, p)
% Input model: real array (dimensionless); scalar expansion supported.
% Input x: real array (dimensionless); scalar expansion supported.
% Input u: real array (dimensionless); scalar expansion supported.
% Input nu: real array (dimensionless); scalar expansion supported.
% Input r: real array (dimensionless); scalar expansion supported.
% Input p: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('uncertainty_budget', 1, varargin{:});
end

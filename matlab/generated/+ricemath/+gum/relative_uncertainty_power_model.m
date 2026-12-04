function result = relative_uncertainty_power_model(varargin)
% RELATIVE_UNCERTAINTY_POWER_MODEL Relative uncertainty power model.
% Usage: result = ricemath.gum.relative_uncertainty_power_model(p, x, u)
% Input p: real array (dimensionless); scalar expansion supported.
% Input x: real array (dimensionless); scalar expansion supported.
% Input u: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('relative_uncertainty_power_model', 1, varargin{:});
end

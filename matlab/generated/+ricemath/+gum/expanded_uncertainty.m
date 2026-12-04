function result = expanded_uncertainty(varargin)
% EXPANDED_UNCERTAINTY Expanded uncertainty.
% Usage: result = ricemath.gum.expanded_uncertainty(u_c, p, nu)
% Input u_c: real array (quantity units); scalar expansion supported.
% Input p: real array (dimensionless); scalar expansion supported.
% Input nu: real array (dimensionless); scalar expansion supported.
% Output precision: single if any numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('expanded_uncertainty', 0, varargin{:});
end

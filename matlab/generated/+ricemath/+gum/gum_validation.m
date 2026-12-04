function result = gum_validation(varargin)
% GUM_VALIDATION Gum validation.
% Usage: result = ricemath.gum.gum_validation(y, u_expanded, low, high, u_mc, significant_digits)
% Input y: real array (dimensionless); scalar expansion supported.
% Input u_expanded: real array (dimensionless); scalar expansion supported.
% Input low: real array (dimensionless); scalar expansion supported.
% Input high: real array (dimensionless); scalar expansion supported.
% Input u_mc: real array (dimensionless); scalar expansion supported.
% Input significant_digits: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('gum_validation', 1, varargin{:});
end

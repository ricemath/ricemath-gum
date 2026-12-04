function result = type_a_correlation(varargin)
% TYPE_A_CORRELATION Type a correlation.
% Usage: result = ricemath.gum.type_a_correlation(x, y)
% Input x: real array (dimensionless); scalar expansion supported.
% Input y: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('type_a_correlation', 1, varargin{:});
end

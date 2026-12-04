function result = second_order_standard_uncertainty(varargin)
% SECOND_ORDER_STANDARD_UNCERTAINTY Second order standard uncertainty.
% Usage: result = ricemath.gum.second_order_standard_uncertainty(model, x, u)
% Input model: real array (dimensionless); scalar expansion supported.
% Input x: real array (dimensionless); scalar expansion supported.
% Input u: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('second_order_standard_uncertainty', 1, varargin{:});
end

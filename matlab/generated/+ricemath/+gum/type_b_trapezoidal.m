function result = type_b_trapezoidal(varargin)
% TYPE_B_TRAPEZOIDAL Type b trapezoidal.
% Usage: result = ricemath.gum.type_b_trapezoidal(half_width, beta)
% Input half_width: real array (quantity units); scalar expansion supported.
% Input beta: real array (dimensionless); scalar expansion supported.
% Output precision: single if any numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('type_b_trapezoidal', 0, varargin{:});
end

function result = type_b_curvilinear_trapezoidal(varargin)
% TYPE_B_CURVILINEAR_TRAPEZOIDAL Type b curvilinear trapezoidal.
% Usage: result = ricemath.gum.type_b_curvilinear_trapezoidal(half_width, d)
% Input half_width: real array (quantity units); scalar expansion supported.
% Input d: real array (quantity units); scalar expansion supported.
% Output precision: single if any numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('type_b_curvilinear_trapezoidal', 0, varargin{:});
end

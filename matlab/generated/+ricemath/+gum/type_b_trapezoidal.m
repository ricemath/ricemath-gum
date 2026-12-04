function [result, err] = type_b_trapezoidal(varargin)
% TYPE_B_TRAPEZOIDAL Type b trapezoidal.
% Usage: result = ricemath.gum.type_b_trapezoidal(half_width, beta)
% Input half_width: real array (quantity units); scalar expansion supported.
% Input beta: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('type_b_trapezoidal', 0, varargin{:});
    else
        result = ricemath_gum_call('type_b_trapezoidal', 0, varargin{:});
    end
end

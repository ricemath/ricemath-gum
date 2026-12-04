function [result, err] = type_b_rectangular(varargin)
% TYPE_B_RECTANGULAR Type b rectangular.
% Usage: result = ricemath.gum.type_b_rectangular(half_width)
% Input half_width: real array (quantity units); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('type_b_rectangular', 0, varargin{:});
    else
        result = ricemath_gum_call('type_b_rectangular', 0, varargin{:});
    end
end

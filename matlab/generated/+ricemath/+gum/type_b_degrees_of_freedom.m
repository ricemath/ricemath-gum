function [result, err] = type_b_degrees_of_freedom(varargin)
% TYPE_B_DEGREES_OF_FREEDOM Type b degrees of freedom.
% Usage: result = ricemath.gum.type_b_degrees_of_freedom(relative_uncertainty)
% Input relative_uncertainty: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('type_b_degrees_of_freedom', 0, varargin{:});
    else
        result = ricemath_gum_call('type_b_degrees_of_freedom', 0, varargin{:});
    end
end

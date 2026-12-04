function result = type_b_degrees_of_freedom(varargin)
% TYPE_B_DEGREES_OF_FREEDOM Type b degrees of freedom.
% Usage: result = ricemath.gum.type_b_degrees_of_freedom(relative_uncertainty)
% Input relative_uncertainty: real array (dimensionless); scalar expansion supported.
% Output precision: single if any numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('type_b_degrees_of_freedom', 0, varargin{:});
end

function result = effective_degrees_of_freedom(varargin)
% EFFECTIVE_DEGREES_OF_FREEDOM Effective degrees of freedom.
% Usage: result = ricemath.gum.effective_degrees_of_freedom(c, u, nu)
% Input c: real array (dimensionless); scalar expansion supported.
% Input u: real array (dimensionless); scalar expansion supported.
% Input nu: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('effective_degrees_of_freedom', 1, varargin{:});
end

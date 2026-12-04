function result = sensitivity_coefficients(varargin)
% SENSITIVITY_COEFFICIENTS Sensitivity coefficients.
% Usage: result = ricemath.gum.sensitivity_coefficients(model, x)
% Input model: real array (dimensionless); scalar expansion supported.
% Input x: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('sensitivity_coefficients', 1, varargin{:});
end

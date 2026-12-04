function result = mixed_derivatives(varargin)
% MIXED_DERIVATIVES Mixed derivatives.
% Usage: result = ricemath.gum.mixed_derivatives(model, x, i, j)
% Input model: real array (dimensionless); scalar expansion supported.
% Input x: real array (dimensionless); scalar expansion supported.
% Input i: real array (dimensionless); scalar expansion supported.
% Input j: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('mixed_derivatives', 1, varargin{:});
end

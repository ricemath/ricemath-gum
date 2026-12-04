function result = normal_cdf(varargin)
% NORMAL_CDF Normal cdf.
% Usage: result = ricemath.gum.normal_cdf(z)
% Input z: real array (dimensionless); scalar expansion supported.
% Output precision: single if any numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('normal_cdf', 0, varargin{:});
end

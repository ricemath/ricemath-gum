function result = output_covariance(varargin)
% OUTPUT_COVARIANCE Output covariance.
% Usage: result = ricemath.gum.output_covariance(c, m, v)
% Input c: real array (dimensionless); scalar expansion supported.
% Input m: real array (dimensionless); scalar expansion supported.
% Input v: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('output_covariance', 1, varargin{:});
end

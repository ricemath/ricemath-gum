function result = combined_standard_uncertainty_covariance(varargin)
% COMBINED_STANDARD_UNCERTAINTY_COVARIANCE Combined standard uncertainty covariance.
% Usage: result = ricemath.gum.combined_standard_uncertainty_covariance(c, v)
% Input c: real array (dimensionless); scalar expansion supported.
% Input v: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('combined_standard_uncertainty_covariance', 1, varargin{:});
end

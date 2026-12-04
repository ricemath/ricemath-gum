function result = mc_multivariate_summary(varargin)
% MC_MULTIVARIATE_SUMMARY Mc multivariate summary.
% Usage: result = ricemath.gum.mc_multivariate_summary(values, m)
% Input values: real array (dimensionless); scalar expansion supported.
% Input m: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('mc_multivariate_summary', 1, varargin{:});
end

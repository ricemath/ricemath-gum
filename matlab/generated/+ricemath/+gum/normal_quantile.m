function result = normal_quantile(varargin)
% NORMAL_QUANTILE Normal quantile.
% Usage: result = ricemath.gum.normal_quantile(p)
% Input p: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('normal_quantile', 0, varargin{:});
end

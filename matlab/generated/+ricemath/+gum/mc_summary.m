function result = mc_summary(varargin)
% MC_SUMMARY Mc summary.
% Usage: result = ricemath.gum.mc_summary(values, p)
% Input values: real array (dimensionless); scalar expansion supported.
% Input p: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('mc_summary', 1, varargin{:});
end

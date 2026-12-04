function [result, err] = normal_cdf(varargin)
% NORMAL_CDF Normal cdf.
% Usage: result = ricemath.gum.normal_cdf(z)
% Input z: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('normal_cdf', 0, varargin{:});
    else
        result = ricemath_gum_call('normal_cdf', 0, varargin{:});
    end
end

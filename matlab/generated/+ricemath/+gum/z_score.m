function [result, err] = z_score(varargin)
% Z_SCORE Z score.
% Usage: result = ricemath.gum.z_score(x, assigned, sigma_pt)
% Input x: real array (dimensionless); scalar expansion supported.
% Input assigned: real array (dimensionless); scalar expansion supported.
% Input sigma_pt: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('z_score', 0, varargin{:});
    else
        result = ricemath_gum_call('z_score', 0, varargin{:});
    end
end

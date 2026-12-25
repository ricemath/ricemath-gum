function [result, err] = zeta_score(varargin)
% ZETA_SCORE Zeta score.
% Usage: result = ricemath.gum.zeta_score(x, u_x, x_ref, u_ref)
% Input x: real array (dimensionless); scalar expansion supported.
% Input u_x: real array (dimensionless); scalar expansion supported.
% Input x_ref: real array (dimensionless); scalar expansion supported.
% Input u_ref: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('zeta_score', 0, varargin{:});
    else
        result = ricemath_gum_call('zeta_score', 0, varargin{:});
    end
end

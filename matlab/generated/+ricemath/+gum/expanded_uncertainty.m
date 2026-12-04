function [result, err] = expanded_uncertainty(varargin)
% EXPANDED_UNCERTAINTY Expanded uncertainty.
% Usage: result = ricemath.gum.expanded_uncertainty(u_c, p, nu)
% Input u_c: real array (quantity units); scalar expansion supported.
% Input p: real array (dimensionless); scalar expansion supported.
% Input nu: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('expanded_uncertainty', 0, varargin{:});
    else
        result = ricemath_gum_call('expanded_uncertainty', 0, varargin{:});
    end
end

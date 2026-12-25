function [result, err] = guard_band_simple(varargin)
% GUARD_BAND_SIMPLE Guard band simple.
% Usage: result = ricemath.gum.guard_band_simple(expanded_uncertainty, multiplier)
% Input expanded_uncertainty: real array (dimensionless); scalar expansion supported.
% Input multiplier: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('guard_band_simple', 0, varargin{:});
    else
        result = ricemath_gum_call('guard_band_simple', 0, varargin{:});
    end
end

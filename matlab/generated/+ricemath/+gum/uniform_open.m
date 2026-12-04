function [result, err] = uniform_open(varargin)
% UNIFORM_OPEN Uniform open.
% Usage: result = ricemath.gum.uniform_open(bits)
% Input bits: real array (dimensionless); scalar expansion supported.
% Use uniform_open(bits, 'single') for f32.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('uniform_open', 0, varargin{:});
    else
        result = ricemath_gum_call('uniform_open', 0, varargin{:});
    end
end

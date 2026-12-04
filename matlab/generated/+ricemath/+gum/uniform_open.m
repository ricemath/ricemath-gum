function result = uniform_open(varargin)
% UNIFORM_OPEN Uniform open.
% Usage: result = ricemath.gum.uniform_open(bits)
% Input bits: real array (dimensionless); scalar expansion supported.
% Output precision: single if any numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('uniform_open', 0, varargin{:});
end

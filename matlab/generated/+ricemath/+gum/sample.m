function result = sample(varargin)
% SAMPLE Sample.
% Usage: result = ricemath.gum.sample(distribution, rng)
% Input distribution: real array (dimensionless); scalar expansion supported.
% Input rng: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('sample', 1, varargin{:});
end

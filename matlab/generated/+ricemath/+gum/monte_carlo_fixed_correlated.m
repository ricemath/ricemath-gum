function [result, err] = monte_carlo_fixed_correlated(varargin)
% MONTE_CARLO_FIXED_CORRELATED Monte carlo fixed correlated.
% Usage: result = ricemath.gum.monte_carlo_fixed_correlated(model, mean, v, rng, p, values)
% Input model: real vector.
% Input mean: real vector.
% Input v: real vector.
% Input rng: real vector.
% Input p: real vector.
% Input values: real vector.
% Slices: real vectors; row-major matrices; no broadcasting.
% Callbacks: function handles; rng returns a uint64 word.
% A uint64 rng input selects call-local SplitMix64 with that seed.
% Monte Carlo uint64 model 0/1/2 selects sum/product/sum of squares.
% Taylor: 2-by-n duals or 10-by-n jets; return all coefficients.
% Distributions: 4-by-n columns [a;b;c;kind], as in docs/c-api.md.
% Mutable buffers are owned copies, returned as named column fields.
% The out field (or direct result) follows the C record field order.
% Monte Carlo values set trial count/capacity; work is automatic.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('monte_carlo_fixed_correlated', 1, varargin{:});
    else
        result = ricemath_gum_call('monte_carlo_fixed_correlated', 1, varargin{:});
    end
end

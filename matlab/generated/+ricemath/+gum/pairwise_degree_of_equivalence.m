function [result, err] = pairwise_degree_of_equivalence(varargin)
% PAIRWISE_DEGREE_OF_EQUIVALENCE Pairwise degree of equivalence.
% Usage: result = ricemath.gum.pairwise_degree_of_equivalence(x_i, u_i, x_j, u_j)
% Input x_i: real vector.
% Input u_i: real vector.
% Input x_j: real vector.
% Input u_j: real vector.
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
        [result, err] = ricemath_gum_call('pairwise_degree_of_equivalence', 1, varargin{:});
    else
        result = ricemath_gum_call('pairwise_degree_of_equivalence', 1, varargin{:});
    end
end

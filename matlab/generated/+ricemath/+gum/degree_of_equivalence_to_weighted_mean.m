function [result, err] = degree_of_equivalence_to_weighted_mean(varargin)
% DEGREE_OF_EQUIVALENCE_TO_WEIGHTED_MEAN Degree of equivalence to weighted mean.
% Usage: result = ricemath.gum.degree_of_equivalence_to_weighted_mean(values, uncertainties, i)
% Input values: real vector.
% Input uncertainties: real vector.
% Input i: real vector.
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
        [result, err] = ricemath_gum_call('degree_of_equivalence_to_weighted_mean', 1, varargin{:});
    else
        result = ricemath_gum_call('degree_of_equivalence_to_weighted_mean', 1, varargin{:});
    end
end

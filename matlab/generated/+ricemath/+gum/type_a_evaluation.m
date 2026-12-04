function result = type_a_evaluation(varargin)
% TYPE_A_EVALUATION Type a evaluation.
% Usage: result = ricemath.gum.type_a_evaluation(values)
% Input values: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('type_a_evaluation', 1, varargin{:});
end

function [result, err] = student_t_cdf(varargin)
% STUDENT_T_CDF Student t cdf.
% Usage: result = ricemath.gum.student_t_cdf(t, nu)
% Input t: real array (dimensionless); scalar expansion supported.
% Input nu: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('student_t_cdf', 0, varargin{:});
    else
        result = ricemath_gum_call('student_t_cdf', 0, varargin{:});
    end
end

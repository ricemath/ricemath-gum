function [result, err] = consumer_risk(varargin)
% CONSUMER_RISK Consumer risk.
% Usage: result = ricemath.gum.consumer_risk(y0, u0, lower, upper, a_lower, a_upper, u_m)
% Input y0: real array (dimensionless); scalar expansion supported.
% Input u0: real array (dimensionless); scalar expansion supported.
% Input lower: real array (dimensionless); scalar expansion supported.
% Input upper: real array (dimensionless); scalar expansion supported.
% Input a_lower: real array (dimensionless); scalar expansion supported.
% Input a_upper: real array (dimensionless); scalar expansion supported.
% Input u_m: real array (dimensionless); scalar expansion supported.
% Precision: single if a numeric input is single, otherwise double.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% [result, err] returns details on C errors; one output throws.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_gum_call('consumer_risk', 0, varargin{:});
    else
        result = ricemath_gum_call('consumer_risk', 0, varargin{:});
    end
end

function result = type_a_covariance_of_means(varargin)
% TYPE_A_COVARIANCE_OF_MEANS Type a covariance of means.
% Usage: result = ricemath.gum.type_a_covariance_of_means(x, y)
% Input x: real array (dimensionless); scalar expansion supported.
% Input y: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('type_a_covariance_of_means', 1, varargin{:});
end

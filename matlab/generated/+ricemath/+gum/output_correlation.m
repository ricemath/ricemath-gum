function result = output_correlation(varargin)
% OUTPUT_CORRELATION Output correlation.
% Usage: result = ricemath.gum.output_correlation(u_y, m)
% Input u_y: real array (dimensionless); scalar expansion supported.
% Input m: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('output_correlation', 1, varargin{:});
end

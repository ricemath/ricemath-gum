function result = contribution_shares(varargin)
% CONTRIBUTION_SHARES Contribution shares.
% Usage: result = ricemath.gum.contribution_shares(c, u)
% Input c: real array (dimensionless); scalar expansion supported.
% Input u: real array (dimensionless); scalar expansion supported.
% Output: real array, broadcast shape; single if an input is single.
% Errors: ricemath:gum:<C kind>; message includes C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('contribution_shares', 1, varargin{:});
end

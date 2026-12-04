function result = version()
% VERSION Return the C library version string.
% Usage: result = ricemath.gum.version(); no inputs or errors.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_gum_call('version', 0);
end

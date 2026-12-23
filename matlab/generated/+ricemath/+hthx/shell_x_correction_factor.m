function result = shell_x_correction_factor(p, r)
% SHELL_X_CORRECTION_FACTOR shell_j_x: Shell x correction factor (dimensionless).
% Usage: result = ricemath.hthx.shell_x_correction_factor(p, r)
% Input p: real array, dimensionless.
% Input r: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('shell_x_correction_factor', p, r);
end

function result = shell_j_correction_factor(p, r)
% SHELL_J_CORRECTION_FACTOR shell_j_x: Shell j correction factor (dimensionless).
% Usage: result = ricemath.hthx.shell_j_correction_factor(p, r)
% Input p: real array, dimensionless.
% Input r: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('shell_j_correction_factor', p, r);
end

function result = shell_j2_ntu1(p, r)
% SHELL_J2_NTU1 shell_j_x: Shell j2 ntu1 (dimensionless).
% Usage: result = ricemath.hthx.shell_j2_ntu1(p, r)
% Input p: real array, dimensionless.
% Input r: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('shell_j2_ntu1', p, r);
end

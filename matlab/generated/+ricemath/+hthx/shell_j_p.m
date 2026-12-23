function result = shell_j_p(ntu1, r)
% SHELL_J_P shell_j_x: Shell j p (dimensionless).
% Usage: result = ricemath.hthx.shell_j_p(ntu1, r)
% Input ntu1: real array, dimensionless.
% Input r: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('shell_j_p', ntu1, r);
end

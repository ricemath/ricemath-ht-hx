function result = shell_tube_ntu(effectiveness, cr, shell_passes)
% SHELL_TUBE_NTU shell_tube: Shell tube ntu (dimensionless).
% Usage: result = ricemath.hthx.shell_tube_ntu(effectiveness, cr, shell_passes)
% Input effectiveness: real array, dimensionless.
% Input cr: real array, dimensionless.
% Input shell_passes: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('shell_tube_ntu', effectiveness, cr, shell_passes);
end

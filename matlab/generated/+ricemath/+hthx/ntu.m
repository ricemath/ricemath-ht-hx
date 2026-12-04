function result = ntu(arrangement, shell_passes, effectiveness, cr)
% NTU rating: NTU by arrangement code (dimensionless).
% Usage: result = ricemath.hthx.ntu(arrangement, shell_passes, effectiveness, cr)
% Input arrangement: real array, dimensionless.
% Input shell_passes: real array, dimensionless.
% Input effectiveness: real array, dimensionless.
% Input cr: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('ntu', arrangement, shell_passes, effectiveness, cr);
end

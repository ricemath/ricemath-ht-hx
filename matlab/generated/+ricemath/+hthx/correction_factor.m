function result = correction_factor(arrangement, shell_passes, p, r)
% CORRECTION_FACTOR correction: Correction factor by arrangement (dimensionless).
% Usage: result = ricemath.hthx.correction_factor(arrangement, shell_passes, p, r)
% Input arrangement: real array, dimensionless.
% Input shell_passes: real array, dimensionless.
% Input p: real array, dimensionless.
% Input r: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('correction_factor', arrangement, shell_passes, p, r);
end

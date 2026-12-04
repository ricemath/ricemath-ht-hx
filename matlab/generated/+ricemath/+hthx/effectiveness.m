function result = effectiveness(arrangement, shell_passes, ntu, cr)
% EFFECTIVENESS rating: Effectiveness by arrangement code (dimensionless).
% Usage: result = ricemath.hthx.effectiveness(arrangement, shell_passes, ntu, cr)
% Input arrangement: real array, dimensionless.
% Input shell_passes: real array, dimensionless.
% Input ntu: real array, dimensionless.
% Input cr: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('effectiveness', arrangement, shell_passes, ntu, cr);
end

function result = crossflow_cmin_mixed_ntu(effectiveness, cr)
% CROSSFLOW_CMIN_MIXED_NTU crossflow_mixed: Crossflow cmin mixed ntu (dimensionless).
% Usage: result = ricemath.hthx.crossflow_cmin_mixed_ntu(effectiveness, cr)
% Input effectiveness: real array, dimensionless.
% Input cr: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('crossflow_cmin_mixed_ntu', effectiveness, cr);
end

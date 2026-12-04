function result = crossflow_both_mixed_ntu(effectiveness, cr)
% CROSSFLOW_BOTH_MIXED_NTU crossflow_mixed: Both-mixed rising-branch NTU (dimensionless).
% Usage: result = ricemath.hthx.crossflow_both_mixed_ntu(effectiveness, cr)
% Input effectiveness: real array, dimensionless.
% Input cr: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('crossflow_both_mixed_ntu', effectiveness, cr);
end

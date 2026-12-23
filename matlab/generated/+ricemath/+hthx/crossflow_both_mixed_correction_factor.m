function result = crossflow_both_mixed_correction_factor(p, r)
% CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR crossflow_both_mixed_f: Crossflow both mixed correction factor (dimensionless).
% Usage: result = ricemath.hthx.crossflow_both_mixed_correction_factor(p, r)
% Input p: real array, dimensionless.
% Input r: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('crossflow_both_mixed_correction_factor', p, r);
end

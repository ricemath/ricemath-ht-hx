function result = crossflow_both_mixed_peak(cr)
% CROSSFLOW_BOTH_MIXED_PEAK crossflow_mixed: Both-mixed peak NTU and effectiveness (dimensionless).
% Usage: result = ricemath.hthx.crossflow_both_mixed_peak(cr)
% Input cr: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('crossflow_both_mixed_peak', cr);
end

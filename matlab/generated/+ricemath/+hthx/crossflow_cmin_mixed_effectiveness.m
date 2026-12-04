function result = crossflow_cmin_mixed_effectiveness(ntu, cr)
% CROSSFLOW_CMIN_MIXED_EFFECTIVENESS crossflow_mixed: Crossflow cmin mixed effectiveness (dimensionless).
% Usage: result = ricemath.hthx.crossflow_cmin_mixed_effectiveness(ntu, cr)
% Input ntu: real array, dimensionless.
% Input cr: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('crossflow_cmin_mixed_effectiveness', ntu, cr);
end

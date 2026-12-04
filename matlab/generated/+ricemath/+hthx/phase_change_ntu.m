function result = phase_change_ntu(effectiveness)
% PHASE_CHANGE_NTU flow_inverse: Phase-change NTU (dimensionless).
% Usage: result = ricemath.hthx.phase_change_ntu(effectiveness)
% Input effectiveness: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('phase_change_ntu', effectiveness);
end

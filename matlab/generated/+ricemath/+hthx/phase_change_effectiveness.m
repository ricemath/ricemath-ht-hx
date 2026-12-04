function result = phase_change_effectiveness(ntu)
% PHASE_CHANGE_EFFECTIVENESS flow: Phase-change effectiveness (dimensionless).
% Usage: result = ricemath.hthx.phase_change_effectiveness(ntu)
% Input ntu: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('phase_change_effectiveness', ntu);
end

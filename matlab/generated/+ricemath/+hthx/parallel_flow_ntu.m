function result = parallel_flow_ntu(effectiveness, cr)
% PARALLEL_FLOW_NTU flow_inverse: Parallel-flow NTU (dimensionless).
% Usage: result = ricemath.hthx.parallel_flow_ntu(effectiveness, cr)
% Input effectiveness: real array, dimensionless.
% Input cr: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('parallel_flow_ntu', effectiveness, cr);
end

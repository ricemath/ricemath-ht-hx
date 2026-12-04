function result = p_and_r(t_in, t_out, t_other_in, t_other_out)
% P_AND_R lmtd: P and R of the temperatures; `out` holds two values, P then R (dimensionless).
% Usage: result = ricemath.hthx.p_and_r(t_in, t_out, t_other_in, t_other_out)
% Input t_in: real array, temperature unit (consistent across inputs).
% Input t_out: real array, temperature unit (consistent across inputs).
% Input t_other_in: real array, temperature unit (consistent across inputs).
% Input t_other_out: real array, temperature unit (consistent across inputs).
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('p_and_r', t_in, t_out, t_other_in, t_other_out);
end

function result = log_mean_temperature_difference(dt_a, dt_b)
% LOG_MEAN_TEMPERATURE_DIFFERENCE lmtd: Log mean temperature difference in the input temperature unit.
% Usage: result = ricemath.hthx.log_mean_temperature_difference(dt_a, dt_b)
% Input dt_a: real array, temperature unit (consistent across inputs).
% Input dt_b: real array, temperature unit (consistent across inputs).
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('log_mean_temperature_difference', dt_a, dt_b);
end

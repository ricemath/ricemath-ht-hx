function result = ua_from_temperatures(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty)
% UA_FROM_TEMPERATURES lmtd: UA from the four temperatures and the duty, by arrangement code.
% Usage: result = ricemath.hthx.ua_from_temperatures(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty)
% Input arrangement: real array, dimensionless.
% Input shell_passes: real array, dimensionless.
% Input t_hot_in: real array, temperature unit (consistent across inputs).
% Input t_hot_out: real array, temperature unit (consistent across inputs).
% Input t_cold_in: real array, temperature unit (consistent across inputs).
% Input t_cold_out: real array, temperature unit (consistent across inputs).
% Input duty: real array, capacity-rate times temperature unit (for example W).
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('ua_from_temperatures', arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty);
end

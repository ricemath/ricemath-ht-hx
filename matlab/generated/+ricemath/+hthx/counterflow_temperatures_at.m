function result = counterflow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)
% COUNTERFLOW_TEMPERATURES_AT flow: Counterflow temperatures at position z; `out` holds two values, hot then cold.
% Usage: result = ricemath.hthx.counterflow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)
% Input t_hot_in: real array, temperature unit (consistent across inputs).
% Input t_cold_in: real array, temperature unit (consistent across inputs).
% Input c_hot: real array, capacity-rate unit (for example W/K).
% Input c_cold: real array, capacity-rate unit (for example W/K).
% Input ua: real array, capacity-rate unit (for example W/K).
% Input z: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('counterflow_temperatures_at', t_hot_in, t_cold_in, c_hot, c_cold, ua, z);
end

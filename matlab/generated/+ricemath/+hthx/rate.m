function result = rate(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua)
% RATE rating: Duty in capacity-rate times temperature units; outlets in inlet temperature units.
% Usage: result = ricemath.hthx.rate(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua)
% Input arrangement: real array, dimensionless.
% Input shell_passes: real array, dimensionless.
% Input t_hot_in: real array, temperature unit (consistent across inputs).
% Input t_cold_in: real array, temperature unit (consistent across inputs).
% Input c_hot: real array, capacity-rate unit (for example W/K).
% Input c_cold: real array, capacity-rate unit (for example W/K).
% Input ua: real array, capacity-rate unit (for example W/K).
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('rate', arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua);
end

function result = size_ua(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty)
% SIZE_UA rating: UA that gives the duty, by arrangement code, in capacity-rate units.
% Usage: result = ricemath.hthx.size_ua(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty)
% Input arrangement: real array, dimensionless.
% Input shell_passes: real array, dimensionless.
% Input t_hot_in: real array, temperature unit (consistent across inputs).
% Input t_cold_in: real array, temperature unit (consistent across inputs).
% Input c_hot: real array, capacity-rate unit (for example W/K).
% Input c_cold: real array, capacity-rate unit (for example W/K).
% Input duty: real array, capacity-rate times temperature unit (for example W).
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('size_ua', arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty);
end

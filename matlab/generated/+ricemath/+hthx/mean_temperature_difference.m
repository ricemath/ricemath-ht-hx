function result = mean_temperature_difference(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out)
% MEAN_TEMPERATURE_DIFFERENCE lmtd: Mean temperature difference by arrangement code, in the input temperature unit.
% Usage: result = ricemath.hthx.mean_temperature_difference(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out)
% Input arrangement: real array, dimensionless.
% Input shell_passes: real array, dimensionless.
% Input t_hot_in: real array, temperature unit (consistent across inputs).
% Input t_hot_out: real array, temperature unit (consistent across inputs).
% Input t_cold_in: real array, temperature unit (consistent across inputs).
% Input t_cold_out: real array, temperature unit (consistent across inputs).
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('mean_temperature_difference', arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out);
end

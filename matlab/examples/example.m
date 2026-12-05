% EXAMPLE Typical heat-exchanger calls; consistent temperatures and capacity rates.
% Copyright (c) 2026 Kevin J. Rice
fprintf('counterflow effectiveness: %.12g\n', ...
        ricemath.hthx.counterflow_effectiveness(2, 0.5));
fprintf('shell tube effectiveness: %.12g\n', ...
        ricemath.hthx.shell_tube_effectiveness(2, 0.5, 2));
fprintf('crossflow unmixed effectiveness: %.12g\n', ...
        ricemath.hthx.crossflow_unmixed_effectiveness(2, 0.5));
fprintf('counterflow LMTD: %.12g\n', ricemath.hthx.counterflow_lmtd(100, 80, 20, 40));
rated = ricemath.hthx.rate(0, 0, 100, 20, 2, 3, 4);
fprintf('rating: %.12g %.12g %.12g\n', rated.duty, rated.t_hot_out, rated.t_cold_out);
[result, err] = ricemath_hthx_call('counterflow_effectiveness', -1, 0.5);
assert(isempty(result));
fprintf('error: status=%d kind=%s field=%s reason=%s\n', ...
        err.status, err.kind_name, err.field, err.reason);

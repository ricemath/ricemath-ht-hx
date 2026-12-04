function result = series_counterflow_effectiveness(unit_effectiveness, cr, units)
% SERIES_COUNTERFLOW_EFFECTIVENESS shell_tube: Effectiveness of counterflow units in series (dimensionless).
% Usage: result = ricemath.hthx.series_counterflow_effectiveness(unit_effectiveness, cr, units)
% Input unit_effectiveness: real array, dimensionless.
% Input cr: real array, dimensionless.
% Input units: real array, dimensionless.
% Output: input shape after broadcasting; single if any input is single.
% Struct fields retain C names; pairs occupy a trailing dimension of size two.
% Errors: ricemath:hthx:<C kind name>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_call('series_counterflow_effectiveness', unit_effectiveness, cr, units);
end

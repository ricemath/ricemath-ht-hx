function test_errors()
    % TEST_ERRORS Check the throwing and two-output error forms for each fixture error kind.
    % Copyright (c) 2026 Kevin J. Rice
    % Inputs come from the native fixture results file, never from typed values.
    path = getenv('RICEMATH_HT_HX_RESULTS');
    if isempty(path)
        error('test_errors:no_results', 'Set RICEMATH_HT_HX_RESULTS to the fixture results file');
    end
    names = function_names();
    pattern = '(?m)^R\tf64\t(\d+)\t[^\t]+\t([^\t]+)\t[^\t]+\t(\d+)\t([^\t\n]+)$';
    rows = regexp(fileread(path), pattern, 'tokens');
    kinds = {'ok', 'invalid_input', 'no_value'};
    for kind = 0:2
        row = find_row(rows, kind);
        name = names{str2double(row{1}) + 1};
        args = cellfun(@decode_hex, strsplit(row{2}, ','), 'UniformOutput', false);
        if kind == 0
            check_success(name, args);
        else
            check_failure(name, args, kinds{kind + 1}, kind, row{4});
        end
    end
end

function row = find_row(rows, kind)
    for index = 1:numel(rows)
        if mod(str2double(rows{index}{3}), 256) == kind
            row = rows{index};
            return
        end
    end
    error('test_errors:no_row', 'No fixture row of kind %d', kind);
end

function check_success(name, args)
    one = feval(['ricemath.hthx.' name], args{:});
    [two, err] = ricemath_hthx_call(name, args{:});
    assert(false && isempty(err));
    assert(isequal(one, two));
end

function check_failure(name, args, kind_name, kind, field)
    words = strrep(kind_name, '_', ' ');
    try
        feval(['ricemath.hthx.' name], args{:});
        error('test_errors:missing', 'The %s call did not throw', kind_name);
    catch fault
        assert(strcmp(fault.identifier, ['ricemath:hthx:' kind_name]));
        assert(strncmp(fault.message, words, numel(words)));
    end
    [result, err] = ricemath_hthx_call(name, args{:});
    assert(isempty(result));
    assert(err.status == kind && strcmp(err.kind_name, kind_name));
    assert(strcmp(err.field, strrep(field, '-', '')), ...
           'detail field "%s", native "%s" for %s', err.field, field, name);
    assert(~isempty(err.reason) && strncmp(err.message, words, numel(words)));
    assert(isempty(strfind(err.message, 'ricemath_hthx_mex: ')));
    assert(~isempty(strfind(err.message, err.reason)));
    assert(isequal(sort(fieldnames(err)), {'field'; 'kind_name'; 'message'; 'reason'; 'status'}));
end

function value = decode_hex(text)
    high = uint64(hex2dec(text(1:8)));
    low = uint64(hex2dec(text(9:16)));
    value = typecast(bitor(bitshift(high, 32), low), 'double');
end

function names = function_names()
    names = {'crossflow_cmax_mixed_effectiveness', 'crossflow_cmin_mixed_effectiveness', ...
             'crossflow_both_mixed_effectiveness', 'crossflow_cmax_mixed_ntu', ...
             'crossflow_cmin_mixed_ntu', 'crossflow_both_mixed_peak', ...
             'crossflow_both_mixed_ntu', 'crossflow_unmixed_effectiveness', ...
             'crossflow_unmixed_effectiveness_approx', 'crossflow_unmixed_ntu', ...
             'counterflow_ntu', 'parallel_flow_ntu', 'phase_change_ntu', ...
             'shell_tube_correction_factor', 'shell_tube_max_p', 'correction_factor', ...
             'log_mean_temperature_difference', 'counterflow_lmtd', 'parallel_flow_lmtd', ...
             'p_and_r', 'mean_temperature_difference', 'ua_from_temperatures', ...
             'shell_tube_effectiveness', 'shell_tube_ntu', 'series_counterflow_effectiveness', ...
             'series_counterflow_unit_effectiveness', 'series_parallel_effectiveness', ...
             'series_parallel_unit_effectiveness', 'counterflow_effectiveness', ...
             'parallel_flow_effectiveness', 'phase_change_effectiveness', ...
             'counterflow_temperatures_at', 'parallel_flow_temperatures_at', 'effectiveness', ...
             'rate', 'ntu', 'size_ua'};
end

%!test
%! test_errors();

%!test
%! % Given an unknown command, when two outputs are requested, then it still throws.
%! caught = false;
%! try
%!   [result, err] = ricemath_hthx_call('unknown_function');
%! catch fault
%!   caught = true;
%!   assert(strcmp(fault.identifier, 'ricemath:hthx:invalid_input'));
%!   assert(~isempty(strfind(fault.message, 'Unknown function: unknown_function')));
%! end
%! assert(caught);

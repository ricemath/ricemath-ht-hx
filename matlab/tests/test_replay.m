function test_replay()
    % TEST_REPLAY Replay every native fixture result line through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    % Each R line holds the native status, result bits and detail field; END holds the count.
    path = getenv('RICEMATH_HT_HX_RESULTS');
    if isempty(path)
        error('test_replay:no_results', ...
              'Set RICEMATH_HT_HX_RESULTS to the file written by the fixture_results example');
    end
    names = function_names();
    bound = ricemath_hthx_mex('functions');
    % Not in the WebAssembly native list yet (rows PART-2 to PART-4): exact names.
    pending = {'crossflow_both_mixed_correction_factor', 'shell_f_p', 'shell_f_ntu1', ...
               'shell_f_correction_factor', 'shell_j_p', 'shell_j_ntu1', ...
               'shell_j_correction_factor', 'shell_x_p', 'shell_x_ntu1', ...
               'shell_x_correction_factor', 'shell_j2_p', ...
               'shell_j2_ntu1', 'shell_j2_correction_factor'};
    same = isempty(setdiff(names, bound)) && isempty(setdiff(bound, [names, pending]));
    same = same && isempty(intersect(names, pending));
    assert(same, ...
           'bound functions differ from the native function list');
    lines = strsplit(strtrim(fileread(path)), "\n");
    seen = false(2, numel(names));
    count = 0;
    ending = -1;
    differences = {};
    total = 0;
    started = tic();
    for index = 1:numel(lines)
        fields = strsplit(lines{index});
        if strcmp(fields{1}, 'END')
            ending = str2double(fields{2});
            continue
        end
        assert(strcmp(fields{1}, 'R') && numel(fields) == 8, 'bad line %d', index);
        count = count + 1;
        id = str2double(fields{3}) + 1;
        if id > numel(names)
            continue  % F factor numbers: replayed from the reference files elsewhere
        end
        seen(1 + strcmp(fields{2}, 'f32'), id) = true;
        message = check_row(fields, names{id});
        if ~isempty(message)
            total = total + 1;
            differences{end + 1} = sprintf('%s (%s): %s', fields{4}, names{id}, message);
        end
    end
    fprintf('replayed %d lines in %.1f s; %d differences\n', count, toc(started), total);
    fprintf('%s\n', differences{1:min(10, numel(differences))});
    assert(count == ending, 'line count %d differs from END %d', count, ending);
    assert(all(seen(:)), 'a bound function has no result line');
    assert(total == 0, '%d fixture differences', total);
end

function message = check_row(fields, name)
    args = cellfun(@decode_hex, strsplit(fields{5}, ','), 'UniformOutput', false);
    if strcmp(fields{2}, 'f32')
        args = cellfun(@single, args, 'UniformOutput', false);
    end
    kinds = {'invalid_input', 'no_value', 'no_convergence'};
    kind = 0;
    field = '-';
    bits = '-';
    try
        bits = result_hex(feval(['ricemath.hthx.' name], args{:}));
    catch fault
        kind = find(strcmp(strrep(fault.identifier, 'ricemath:hthx:', ''), kinds));
        if isempty(kind)
            message = ['unexpected error ' fault.identifier ': ' fault.message];
            return
        end
        found = regexp(fault.message, '^invalid input ([^:]+): ', 'tokens', 'once');
        if ~isempty(found)
            field = found{1};
        end
    end
    message = '';
    if kind ~= mod(str2double(fields{7}), 256)
        message = sprintf('status kind %d, native %s', kind, fields{7});
    elseif ~strcmp(field, fields{8})
        message = sprintf('detail field %s, native %s', field, fields{8});
    elseif ~strcmp(bits, fields{6})
        message = sprintf('bits %s, native %s', bits, fields{6});
    end
end

function text = result_hex(out)
    if isstruct(out)
        values = cellfun(@(key) double(out.(key)), fieldnames(out));
    else
        values = double(out(:));
    end
    text = strjoin(cellstr(lower(num2hex(values(:)))), ',');
end

function value = decode_hex(text)
    value = hex2num(text);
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
%! test_replay();

%!test
%! saved = getenv('RICEMATH_HT_HX_RESULTS');
%! setenv('RICEMATH_HT_HX_RESULTS', '');
%! try
%!   test_replay();
%!   message = '';
%! catch fault
%!   message = fault.message;
%! end
%! setenv('RICEMATH_HT_HX_RESULTS', saved);
%! assert(~isempty(strfind(message, 'RICEMATH_HT_HX_RESULTS')));

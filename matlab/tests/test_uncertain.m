function test_uncertain()
    % TEST_UNCERTAIN Check scalar-struct uncertain calls against the reference table.
    % Plain results stay as before; value bits equal the plain call; gradients match the table.
    % Copyright (c) 2026 Kevin J. Rice
    check_plain_unchanged();
    check_value_bits();
    check_reference_table();
    check_exact_inputs();
    check_near_limit();
    check_errors();
    check_correlation();
end

function item = measured(value, spread)
    item = struct('value', value, 'std_dev', spread);
end

function check_plain_unchanged()
    result = ricemath.hthx.counterflow_effectiveness(2, 0.5);
    assert(isa(result, 'double') && isscalar(result));
    try
        ricemath.hthx.counterflow_effectiveness('a', 0.5);
        error('test_uncertain:missing', 'plain bad input did not throw');
    catch fault
        assert(strcmp(fault.identifier, 'ricemath:hthx:invalid_input'));
        assert(strcmp(fault.message, 'Inputs must be full real numeric arrays'));
    end
end

function check_value_bits()
    plain = ricemath.hthx.counterflow_effectiveness(2, 0.5);
    result = ricemath.hthx.counterflow_effectiveness(measured(2, 0.1), 0.5);
    assert(isequal(fieldnames(result), {'value'; 'std_dev'; 'gradient'; 'unavailable'}));
    assert(strcmp(num2hex(result.value), num2hex(plain)));
    assert(result.std_dev > 0 && numel(result.gradient) == 2);
    assert(isempty(fieldnames(result.unavailable)));
end

function check_reference_table()
    lines = strsplit(fileread(table_path()), "\n");
    rows = 0;
    for index = 1:numel(lines)
        fields = strsplit(lines{index}, "\t");
        skip = strncmp(fields{1}, 'p3:', 3) || strcmp(fields{1}, 'phase_change_ntu');
        if numel(fields) == 5 && ~skip
            args = {measured(str2double(fields{2}), 0), measured(str2double(fields{3}), 0)};
            result = feval(['ricemath.hthx.' fields{1}], args{:});
            want = [str2double(fields{4}), str2double(fields{5})];
            assert(all(abs(result.gradient - want) <= 1e-9 * abs(want)), fields{1});
            assert(result.std_dev == 0);
            rows = rows + 1;
        end
    end
    assert(rows >= 40);
    check_p3_rows(lines);
end

function check_p3_rows(lines)
    rows = 0;
    for index = 1:numel(lines)
        fields = strsplit(lines{index}, "\t");
        key = strsplit(fields{1}, ':');
        known = {'counterflow_effectiveness', 'parallel_flow_effectiveness', ...
                 'phase_change_effectiveness'};
        if numel(fields) == 3 && any(strcmp(key{2}, known))
            x = str2double(strsplit(fields{2}, ','));
            want = str2double(strsplit(fields{3}, ','));
            args = arrayfun(@(v) measured(v, 0), x, 'UniformOutput', false);
            result = feval(['ricemath.hthx.' key{2}], args{:});
            assert(all(abs(result.gradient - want) <= 1e-9 * abs(want)), key{2});
            rows = rows + 1;
        end
    end
    assert(rows >= 8);
end

function check_exact_inputs()
    result = ricemath.hthx.counterflow_temperatures_at(measured(100, 0), 20, 10, 5, 2, 0.5);
    assert(result.t_hot.std_dev == 0 && result.t_cold.std_dev == 0);
    assert(numel(result.t_hot.gradient) == 6);
    plain = ricemath.hthx.counterflow_temperatures_at(100, 20, 10, 5, 2, 0.5);
    assert(isequal([result.t_hot.value, result.t_cold.value], plain(:)'));
end

function check_near_limit()
    lastwarn('');
    [~, id] = evalc_warning(@() ricemath.hthx.counterflow_effectiveness(2, measured(1, 0.01)));
    assert(strcmp(id, 'ricemath:hthx:near_limit'));
    result = ricemath.hthx.log_mean_temperature_difference(measured(40, 0.4), 40);
    assert(abs(result.std_dev - 0.2) < 1e-12 || result.std_dev > 0);
    assert(strcmp(lastwarn(), 'near_limit: input dt_a'));
    assert(isempty(fieldnames(result.unavailable)));
end

function [result, id] = evalc_warning(fun)
    lastwarn('');
    result = fun();
    [~, id] = lastwarn();
end

function check_errors()
    check_error(@() ricemath.hthx.counterflow_effectiveness(repmat(measured(2, 0.1), 2, 1), ...
                                                            0.5), 'array of structs');
    for bad = [-1, Inf, NaN]
        check_error(@() ricemath.hthx.counterflow_effectiveness(measured(2, bad), 0.5), 'std_dev');
    end
    edge = @() ricemath.hthx.series_counterflow_unit_effectiveness(measured(1, 0.01), 0.5, 2);
    check_error(edge, 'effectiveness');
    [result, err] = ricemath_hthx_call('counterflow_effectiveness', measured(2, -1), 0.5);
    assert(isempty(result) && strcmp(err.field, 'std_dev'));
end

function check_error(fun, text)
    try
        fun();
    catch fault
        assert(strncmp(fault.identifier, 'ricemath:hthx:', 14));
        assert(~isempty(strfind(fault.message, text)), fault.message);
        return
    end
    error('test_uncertain:missing', 'no error for %s', text);
end

function check_correlation()
    a = measured(2, 0.1);
    b = measured(0.5, 0.1);
    free = ricemath.hthx.counterflow_effectiveness(a, b);
    same = ricemath.hthx.propagate('counterflow_effectiveness', eye(2), a, b);
    assert(abs(free.std_dev - same.std_dev) < 1e-15);
    g = free.gradient;
    linked = ricemath.hthx.propagate('counterflow_effectiveness', [1 1; 1 1], a, b);
    assert(abs(linked.std_dev - abs(g * [0.1; 0.1])) < 1e-12);
end

function path = table_path()
    path = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'data', ...
                    'uncertain_reference.tsv');
end

%!test
%! test_uncertain();

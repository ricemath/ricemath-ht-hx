function test_part1()
    % TEST_PART1 Check gateway dispatch, precision, shapes, errors and wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    % Expected bits come from one native Rust fixture_results run, never an oracle.
    text = fileread(getenv('RICEMATH_HT_HX_RESULTS'));
    names = {'counterflow_effectiveness', 'log_mean_temperature_difference', ...
             'shell_tube_correction_factor'};
    ids = [28, 16, 13];
    for index = 1:numel(names)
        for precision = {'f64', 'f32'}
            pattern = sprintf('(?m)^R\t%s\t%d\t[^\n]+\t0\t[^\n]+$', ...
                              precision{1}, ids(index));
            rows = regexp(text, pattern, 'match');
            assert(~isempty(rows));
            fields = strsplit(rows{min(20, numel(rows))}, '\t');
            args = num2cell(decode_hex(fields{5}));
            expected = decode_hex(fields{6});
            if strcmp(precision{1}, 'f32')
                args = cellfun(@single, args, 'UniformOutput', false);
                expected = single(expected);
            end
            actual = feval(['ricemath.hthx.' names{index}], args{:});
            assert(strcmp(class(actual), class(expected)));
            assert(isequal(typecast(actual, 'uint8'), typecast(expected, 'uint8')), ...
                   [names{index} ' ' precision{1} ' ' num2hex(actual) ' != ' num2hex(expected)]);
        end
    end
    out = ricemath.hthx.counterflow_effectiveness([1; 2], [0, 0.5, 1]);
    assert(isequal(size(out), [2, 3]));
    assert(out(2, 2) == ricemath.hthx.counterflow_effectiveness(2, 0.5));
    assert(isequal(size(ricemath.hthx.phase_change_effectiveness(zeros(0, 3))), [0, 3]));
    try
        ricemath.hthx.counterflow_effectiveness(-1, 0.5);
        error('test:missing_error', 'Invalid input was accepted');
    catch fault
        assert(strcmp(fault.identifier, 'ricemath:hthx:invalid_input'));
    end
    rating = ricemath.hthx.rate(0, 0, [100; 120], 20, 2, 3, single(4));
    assert(isa(rating.duty, 'single') && isequal(size(rating.t_hot_out), [2, 1]));
    assert(isequal(sort(fieldnames(rating)), {'duty'; 't_cold_out'; 't_hot_out'}));
    pair = ricemath.hthx.p_and_r(20, 40, 100, 80);
    assert(isequal(size(pair), [1, 1, 2]));
    peak = ricemath.hthx.crossflow_both_mixed_peak(0.5);
    assert(peak.ntu > 0 && peak.effectiveness > 0);
    version = regexp(fileread('Cargo.toml'), 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(ricemath.hthx.version(), version{1}));
    [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    names = strsplit(strtrim(listing), '\n');
    % propagate is a gateway kind with its own wrapper, not a listed function.
    plain_names = names(~strcmp(names, 'propagate'));
    assert(isequal(sort(plain_names(:)), sort(ricemath_hthx_mex('functions'))));
    for index = 1:numel(names)
        assert(exist(fullfile('matlab/generated/+ricemath/+hthx', [names{index} '.m']), ...
                     'file') == 2);
    end
end

function values = decode_hex(text)
    parts = strsplit(text, ',');
    bits = cellfun(@(x) bitor(bitshift(uint64(hex2dec(x(1:8))), 32), ...
                              uint64(hex2dec(x(9:16)))), parts);
    values = typecast(bits, 'double');
end

%!test
%! test_part1();

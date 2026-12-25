function failures = run_tests()
    % RUN_TESTS Run all MATLAB/Octave binding tests and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for index = 1:numel(files)
        path = fullfile(files(index).folder, files(index).name);
        [passed, total] = test(path, 'quiet');
        if passed < total
            % Name the failing file in the log, then rerun it verbosely so the messages show.
            fprintf('FAILED %s: %d of %d tests passed\n', files(index).name, passed, total);
            test(path, 'verbose');
        end
        failures = failures + total - passed;
    end
end

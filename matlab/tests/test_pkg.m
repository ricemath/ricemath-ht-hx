function test_pkg(work)
    % TEST_PKG Install with isolated paths and package databases in a child Octave.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        work = tempname();
        mkdir(work);
        cleanup = onCleanup(@() rmdir(work, 's'));
        expression = ['addpath(' matlab_quote(fullfile(root, 'matlab', 'tests')) ...
                      '); test_pkg(' matlab_quote(work) ')'];
        command = ['env XDG_CONFIG_HOME=' shell_quote(work) ...
                   ' octave --no-gui --no-window-system --norc --quiet --eval ' ...
                   shell_quote(expression)];
        [status, output] = system(command);
        assert(status == 0, 'Isolated package test failed: %s', output);
        return
    end
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = fullfile(root, 'target', 'matlab', ['ricemath_hthx_mex.' mexext()]);
    archive = build_pkg(fullfile(work, 'build'), mex_file);
    assert(exist(archive, 'file') == 2);
    pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'packages'));
    pkg('global_list', fullfile(work, 'global_packages'));
    cleanup = onCleanup(@() uninstall());
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-hthx');
    resolved = which('ricemath_hthx_mex');
    assert(strncmp(resolved, work, numel(work)), 'MEX must come from temporary package');
    resolved = which('ricemath.hthx.counterflow_effectiveness');
    assert(strncmp(resolved, work, numel(work)), 'Wrapper must come from temporary package');
    assert(ricemath.hthx.counterflow_effectiveness(1, 1) == 0.5);
    assert(strcmp(ricemath.hthx.version(), '0.1.0'));
    pkg('unload', 'ricemath-hthx');
    pkg('uninstall', '-local', 'ricemath-hthx');
    assert(isempty(pkg('list')));
end

function uninstall()
    if ~isempty(pkg('list', 'ricemath-hthx'))
        pkg('unload', 'ricemath-hthx');
        pkg('uninstall', '-local', 'ricemath-hthx');
    end
end

function quoted = matlab_quote(value)
    quoted = [char(39) strrep(value, char(39), [char(39) char(39)]) char(39)];
end

function quoted = shell_quote(value)
    quoted = [char(39) strrep(value, char(39), [char(39) '"' char(39) '"' char(39)]) char(39)];
end

%!test
%! % Given the builder, when installed in isolation, then the package supplies the call.
%! test_pkg();

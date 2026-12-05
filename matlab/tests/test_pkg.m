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
    check_archive(archive, work, root);
    caught = false;
    try
        build_pkg(fullfile(root, 'matlab', 'pkg', 'forbidden-output'), mex_file);
    catch fault
        caught = true;
        assert(~isempty(strfind(fault.message, 'outside the checkout')));
    end
    assert(caught && exist(fullfile(root, 'matlab', 'pkg', 'forbidden-output'), 'dir') == 0);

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
    version = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                     'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(ricemath.hthx.version(), version{1}));
    pkg('unload', 'ricemath-hthx');
    pkg('uninstall', '-local', 'ricemath-hthx');
    assert(isempty(pkg('list')));
end

function check_archive(archive, work, root)
    unpacked = fullfile(work, 'unpacked');
    mkdir(unpacked);
    untar(archive, unpacked);
    packages = dir(fullfile(unpacked, 'ricemath-hthx-*'));
    assert(numel(packages) == 1);
    package = fullfile(unpacked, packages(1).name);
    for name = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(strcmp(fileread(fullfile(package, name{1})), ...
                      fileread(fullfile(root, name{1}))));
    end
    assert(strcmp(fileread(fullfile(package, 'COPYING')), ...
                  fileread(fullfile(root, 'LICENSE-MIT'))));
    description = fileread(fullfile(package, 'DESCRIPTION'));
    licence = fileread(fullfile(root, 'LICENSE-MIT'));
    holder = regexp(licence, '(?m)^Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(description, ['Author: ' holder])));
    assert(~isempty(strfind(description, ['Maintainer: ' holder])));
    assert(~isempty(strfind(description, 'License: MIT OR Apache-2.0')));
    assert(~isempty(strfind(description, 'Depends: octave (>= 8.0.0)')));
    index = fileread(fullfile(package, 'INDEX'));
    [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    names = strsplit(strtrim(listing), sprintf('\n'));
    for item = 1:numel(names)
        assert(~isempty(strfind(index, [' ricemath.hthx.' names{item} sprintf('\n')])));
        assert(exist(fullfile(package, 'inst', '+ricemath', '+hthx', ...
                              [names{item} '.m']), 'file') == 2);
    end
    staged = dir(fullfile(work, 'build'));
    assert(numel(staged) == 3, 'Only the archive may remain in the output directory');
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

function test_pkg()
    % TEST_PKG Build and load a package without source paths or persistent state.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    saved_list = pkg('local_list');
    saved_global = pkg('global_list');
    [saved_prefix, saved_arch] = pkg('prefix');
    work = tempname();
    mkdir(work);
    cleanup = onCleanup(@() restore(work, saved_path, saved_list, saved_global, ...
                                    saved_prefix, saved_arch));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_hthx_mex');
    archive = build_pkg(fullfile(work, 'build'), mex_file);
    assert(exist(archive, 'file') == 2);
    pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'packages'));
    pkg('global_list', fullfile(work, 'global_packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_hthx_mex ricemath_hthx_call;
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

function restore(work, saved_path, saved_list, saved_global, saved_prefix, saved_arch)
    try
        pkg('unload', 'ricemath-hthx');
        if ~isempty(pkg('list', 'ricemath-hthx'))
            pkg('uninstall', '-local', 'ricemath-hthx');
        end
    catch
        % Restore the caller's package configuration even after an installation failure.
    end
    clear ricemath_hthx_mex ricemath_hthx_call;
    pkg('prefix', saved_prefix, saved_arch);
    pkg('local_list', saved_list);
    pkg('global_list', saved_global);
    path(saved_path);
    if exist(work, 'dir') == 7
        rmdir(work, 's');
    end
end

%!test
%! % Given the builder, when installed in isolation, then the package supplies the call.
%! test_pkg();

function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a platform-specific Octave package entirely under out_dir.
    % Supply a MEX built from this checkout; Python 3 supplies the export list.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    assert(exist(mex_file, 'file') == 3, 'Supply an existing MEX file');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    core_version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, core_version{1}), 'Package and core versions differ');
    out_dir = external_output_dir(out_dir, root);
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-hthx-' version{1}];
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(inst, '+ricemath'));
    copyfile(fullfile(root, 'matlab', 'generated', 'ricemath_hthx_uncertain_info.m'), inst);
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    command = ['python3 -I ' shell_quote(fullfile(root, 'tools', 'matlab', 'gen_mex.py')) ...
               ' --list'];
    [status, listing] = system(command);
    assert(status == 0, 'Cannot list generated exports');
    names = strsplit(strtrim(listing), sprintf('\n'));
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'Cannot write INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-hthx >> Heat exchanger calculations\nHeat exchangers\n');
    for item = 1:numel(names)
        fprintf(index, ' ricemath.hthx.%s\n', names{item});
    end
    fprintf(index, ' ricemath.hthx.version\n');
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function out_dir = external_output_dir(out_dir, root)
    out_dir = make_absolute_filename(out_dir);
    parent = out_dir;
    while exist(parent, 'dir') ~= 7
        parent = fileparts(parent);
    end
    parent = canonicalize_file_name(parent);
    root = canonicalize_file_name(root);
    assert(~strcmp(parent, root) && ...
           ~strncmp(parent, [root filesep], numel(root) + 1), ...
           'Package output must be outside the checkout');
    if exist(out_dir, 'dir') ~= 7
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
end

function quoted = shell_quote(value)
    quoted = [char(39) strrep(value, char(39), [char(39) '"' char(39) '"' char(39)]) char(39)];
end

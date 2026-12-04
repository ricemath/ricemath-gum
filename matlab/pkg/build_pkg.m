function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an Octave binary package entirely under out_dir.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'MEX file does not exist');
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    assert(~strcmp(out_dir, root) && ~strncmp(out_dir, [root filesep], numel(root) + 1), ...
           'Package output must be outside the checkout');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    core_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, core_version{1}), 'Package and Cargo versions differ');
    name = ['ricemath-gum-' version{1}];
    stage = tempname(out_dir);
    folder = fullfile(stage, name);
    mkdir(folder);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    inst = fullfile(folder, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_gum_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), folder);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(folder, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), folder);
    copyfile(fullfile(root, 'LICENSE-APACHE'), folder);
    [status, listed] = system(sprintf('python3 -I "%s" --list', ...
                             fullfile(root, 'tools', 'matlab', 'gen_mex.py')));
    assert(status == 0, 'Could not list bindings');
    names = strsplit(strtrim(listed));
    index = fopen(fullfile(folder, 'INDEX'), 'w');
    assert(index >= 0, 'Could not write INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-gum >> Measurement uncertainty\nGUM functions\n');
    for number = 1:numel(names)
        fprintf(index, ' ricemath.gum.%s\n', names{number});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

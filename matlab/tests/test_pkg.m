function test_pkg()
    % TEST_PKG Build and install outside the checkout with isolated package state.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    old_path = path();
    prefix = pkg('prefix');
    archprefix = pkg('prefix', 'dummy');
    local_list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, old_path, prefix, archprefix, local_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_gum_mex'));
    assert(exist(archive, 'file') == 2);
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(which('ricemath_gum_mex')));
    clear ricemath_gum_mex ricemath_gum_call;
    pkg('load', 'ricemath-gum');
    assert(strncmp(which('ricemath_gum_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.gum.normal_cdf'), folder, numel(folder)));
    [value, problem] = ricemath.gum.normal_cdf(0);
    assert(isempty(problem) && isequal(value, 0.5));
    pkg('unload', 'ricemath-gum');
    pkg('uninstall', '-local', 'ricemath-gum');
end

function restore_package(folder, old_path, prefix, archprefix, local_list)
    % Restore caller paths and registry before removing the temporary tree.
    clear ricemath_gum_mex ricemath_gum_call;
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    path(old_path);
    rmdir(folder, 's');
end

%!test
%! % Given a built MEX, When installed in a temporary prefix, Then package calls work.
%! test_pkg();

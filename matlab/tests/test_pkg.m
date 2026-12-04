function test_pkg(folder, archive)
    % TEST_PKG Probe installation in a child process with temporary package state.
    % Copyright (c) 2026 Kevin J. Rice
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('global_list', fullfile(folder, 'global_packages'));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-gum');
    cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-gum'));
    assert(strncmp(which('ricemath_gum_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.gum.normal_cdf'), folder, numel(folder)));
    [value, problem] = ricemath.gum.normal_cdf(0);
    assert(isempty(problem) && isequal(value, 0.5));
    [value, problem] = ricemath.gum.normal_quantile(-1);
    assert(isempty(value) && strcmp(problem.kind_name, 'invalid_input'));
    pkg('unload', 'ricemath-gum');
end

%!test
%! % Given a built MEX, When installed in a temporary prefix, Then package calls work.
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! old_path = path();
%! restore_path = onCleanup(@() path(old_path));
%! addpath('matlab/pkg');
%! archive = build_pkg(fullfile(folder, 'build'), which('ricemath_gum_mex'));
%! assert(exist(archive, 'file') == 2);
%! % Quote both Octave strings and shell arguments, including paths with apostrophes.
%! quote = @(x) ['''' strrep(x, '''', '''''') ''''];
%! command = sprintf('addpath(%s); test_pkg(%s, %s);', ...
%!                   quote(fullfile(pwd(), 'matlab', 'tests')), quote(folder), quote(archive));
%! shell_quote = @(x) ['''' strrep(x, '''', '''"''"''') ''''];
%! [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ' ...
%!                            shell_quote(command)]);
%! assert(status == 0, output);

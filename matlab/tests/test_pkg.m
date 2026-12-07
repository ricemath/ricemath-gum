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
%! % A task-local TMPDIR may lie inside the checkout, which build_pkg rejects by design.
%! % Use a temporary root outside the checkout; the destination rule stays unchanged.
%! folder = tempname();
%! checkout = canonicalize_file_name(pwd());
%! if strncmp(canonicalize_file_name(fileparts(folder)), checkout, numel(checkout))
%!     folder = tempname('/tmp');
%! end
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! old_path = path();
%! restore_path = onCleanup(@() path(old_path));
%! addpath(fullfile(pwd(), 'matlab', 'pkg'));
%! archive = build_pkg(fullfile(folder, 'build'), which('ricemath_gum_mex'));
%! assert(exist(archive, 'file') == 2);
%! unpacked = fullfile(folder, 'unpacked');
%! mkdir(unpacked);
%! shell_quote = @(x) ['''' strrep(x, '''', '''"''"''') ''''];
%! [status, output] = system(['tar -xzf ' shell_quote(archive) ' -C ' shell_quote(unpacked)]);
%! assert(status == 0, output);
%! packages = dir(fullfile(unpacked, 'ricemath-gum-*'));
%! assert(numel(packages) == 1);
%! package = fullfile(unpacked, packages(1).name);
%! assert(strcmp(fileread(fullfile(package, 'LICENSE-MIT')), fileread('LICENSE-MIT')));
%! assert(strcmp(fileread(fullfile(package, 'LICENSE-APACHE')), fileread('LICENSE-APACHE')));
%! assert(strcmp(fileread(fullfile(package, 'COPYING')), fileread('LICENSE-MIT')));
%! copyright = regexp(fileread('LICENSE-MIT'), 'Copyright[^\n]+', 'match', 'once');
%! description = fileread(fullfile(package, 'DESCRIPTION'));
%! assert(~isempty(strfind(description, ['Author: ' copyright])));
%! assert(~isempty(strfind(description, ['Maintainer: ' copyright])));
%! listing = fileread(fullfile(package, 'INDEX'));
%! names = ricemath_gum_mex('functions');
%! for index = 1:numel(names)
%!     assert(~isempty(strfind(listing, [' ricemath.gum.' names{index} sprintf('\n')])));
%! end
%! % Quote both Octave strings and shell arguments, including paths with apostrophes.
%! quote = @(x) ['''' strrep(x, '''', '''''') ''''];
%! command = sprintf('addpath(%s); test_pkg(%s, %s);', ...
%!                   quote(fullfile(pwd(), 'matlab', 'tests')), quote(folder), quote(archive));
%! [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ' ...
%!                            shell_quote(command)]);
%! assert(status == 0, output);

%!test
%! % Given a checkout output path, When building, Then rejection creates no folder.
%! old_path = path();
%! restore_path = onCleanup(@() path(old_path));
%! addpath(fullfile(pwd(), 'matlab', 'pkg'));
%! destination = tempname(fullfile(pwd(), 'matlab', 'pkg'));
%! try
%!     build_pkg(destination, which('ricemath_gum_mex'));
%!     error('test:missing', 'Expected checkout output rejection');
%! catch caught
%!     assert(~isempty(strfind(caught.message, 'Package output must be outside')));
%! end
%! assert(exist(destination, 'dir') == 0);

%!test
%! % Given an empty output path, When building, Then it fails before staging.
%! old_path = path();
%! restore_path = onCleanup(@() path(old_path));
%! addpath(fullfile(pwd(), 'matlab', 'pkg'));
%! try
%!     build_pkg('', which('ricemath_gum_mex'));
%!     error('test:missing', 'Expected empty output rejection');
%! catch caught
%!     assert(~isempty(strfind(caught.message, 'nonempty directory path')));
%! end

function test_part1()
    % TEST_PART1 Verify scalar bindings, broadcasting, errors and discovery.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given three modules, when called, then bits match one native Rust run.
%! % Expected bits come from the gate's Rust fixture_results run, never literals.
%! fid = fopen(getenv('RICEMATH_GUM_RESULTS'), 'r');
%! assert(fid >= 0);
%! cleanup = onCleanup(@() fclose(fid));
%! count = zeros(1, 3);
%! names = {'normal_cdf', 'student_t_cdf', 'coverage_factor'};
%! while ~feof(fid)
%!     fields = strsplit(fgetl(fid), sprintf('\t'));
%!     if numel(fields) < 8 || ~strcmp(fields{1}, 'R')
%!         continue;
%!     end
%!     module = find(strcmp(fields{3}, {'0', '2', '4'}));
%!     if isempty(module) || ~strcmp(fields{7}, '0')
%!         continue;
%!     end
%!     hexes = strsplit(fields{5}, ',');
%!     args = cellfun(@(h) typecast(bitor(bitshift(uint64(hex2dec(h(1:8))), 32), ...
%!                uint64(hex2dec(h(9:16)))), 'double'), hexes, 'UniformOutput', false);
%!     if strcmp(fields{2}, 'f32')
%!         args = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     actual = feval(['ricemath.gum.' names{module}], args{:});
%!     expected = fields{6};
%!     bits = typecast(double(actual), 'uint64');
%!     assert(strcmpi(dec2hex(bits, numel(expected)), expected));
%!     count(module) = count(module) + 1;
%! endwhile
%! assert(all(count > 0));

%!test
%! % Given broadcast inputs, when evaluated, then shape and precision survive.
%! result = ricemath.gum.student_t_cdf(single([-1; 0; 1]), [1, 3]);
%! assert(isequal(size(result), [3, 2]) && isa(result, 'single'));
%! assert(isequal(result(:, 1), ricemath.gum.student_t_cdf(single([-1; 0; 1]), 1)));
%! assert(isequal(size(ricemath.gum.normal_cdf(zeros(2, 3, 4))), [2, 3, 4]));
%! assert(isempty(ricemath.gum.normal_cdf(zeros(0, 3))));
%! bits = uint64([0, intmax('uint64')]);
%! assert(all(ricemath.gum.uniform_open(bits) > 0));

%!test
%! % Given invalid probability, when called, then the C kind is the identifier.
%! try
%!     ricemath.gum.normal_quantile(-1);
%!     error('test:missing', 'Expected invalid_input');
%! catch caught
%!     assert(strcmp(caught.identifier, 'ricemath:gum:invalid_input'));
%!     assert(~isempty(strfind(caught.message, 'p')));
%! end

%!test
%! % Given the manifest and generator list, when queried, then discovery agrees.
%! manifest = fileread('Cargo.toml');
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(strcmp(ricemath.gum.version(), version{1}));
%! [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status == 0);
%! names = strsplit(strtrim(listed));
%! assert(isequal(sort(names(:)), sort(ricemath_gum_mex('functions'))));
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+gum', [names{index} '.m']), 'file') == 2);
%! end

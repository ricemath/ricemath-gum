function test_conformity()
    % TEST_CONFORMITY Replay conformity and comparison reference rows; check header coverage.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    replay_conformity(fullfile(root, 'tests', 'data', 'conformity.tsv'));
    replay_comparison(fullfile(root, 'tests', 'data', 'comparison.tsv'));
end

function rows = read_rows(path)
    % Read tab separated rows; skip comment lines and the column line.
    lines = strsplit(strtrim(fileread(path)), sprintf('\n'));
    rows = {};
    for k = 1:numel(lines)
        if ~isempty(lines{k}) && lines{k}(1) ~= '#'
            fields = strsplit(lines{k}, sprintf('\t'), 'CollapseDelimiters', false);
            rows{end + 1} = fields; %#ok<AGROW>
        end
    end
end

function x = nums(text, separator)
    % Parse a list of numbers; inf, -inf and nan are allowed.
    parts = strsplit(text, separator);
    x = zeros(1, numel(parts));
    for k = 1:numel(parts)
        x(k) = str2double(parts{k});
    end
end

function check(name, got, want, tol, label)
    % Fail when got differs from want by more than tol (scaled by max(1, |want|)).
    want = want(:);
    got = double(got(:));
    assert(numel(got) == numel(want), sprintf('%s: result length', label));
    for k = 1:numel(want)
        if isinf(want(k)) || isnan(want(k))
            assert(isequaln(got(k), want(k)), sprintf('%s %s: special value', name, label));
        else
            assert(abs(got(k) - want(k)) <= tol * max(1, abs(want(k))), ...
                   sprintf('%s %s: %.17g vs %.17g', name, label, got(k), want(k)));
        end
    end
end

function expect_error(name, args, field)
    % The call must fail; the field names the input, NoValue names the kind.
    [value, err] = feval(['ricemath.gum.' name], args{:});
    assert(isempty(value) && isstruct(err), sprintf('%s: expected error %s', name, field));
    if strcmp(field, 'NoValue')
        assert(strcmp(err.kind_name, 'NoValue') || strcmp(err.kind_name, 'no_value'), name);
    else
        assert(strcmp(err.field, field), sprintf('%s: field %s vs %s', name, err.field, field));
    end
end

function replay_conformity(path)
    rows = read_rows(path);
    count = 0;
    for r = 1:numel(rows)
        row = rows{r};
        name = row{1};
        args = num2cell(nums(row{2}, ' '));
        if strcmp(name, 'decision')
            name = 'conformity_decision';
            args{5} = round(args{5});
        end
        if ~strcmp(row{3}, '-')
            expect_error(name, args, row{3});
        else
            got = feval(['ricemath.gum.' name], args{:});
            if strcmp(name, 'conformity_decision')
                code = double(strncmp(row{4}, 'R', 1));
                assert(got(1) == code, 'decision code');
                want = str2double(strsplit(row{4}, ','){2});
                check(name, got(2), want, str2double(row{7}), 'probability');
            else
                check(name, got, nums(row{4}, ','), str2double(row{7}), 'value');
            end
        end
        count = count + 1;
    end
    assert(count > 100, 'too few conformity rows');
end

function replay_comparison(path)
    rows = read_rows(path);
    kinds = {'En', 'Zeta', 'Z', 'ZPrime'};
    for r = 1:numel(rows)
        row = rows{r};
        name = row{1};
        if strcmp(name, 'function')
            continue
        end
        if strcmp(name, 'score_class')
            args = {str2double(row{3}), find(strcmp(kinds, row{2})) - 1};
        elseif any(strcmp(name, {'consistency_chi_square', 'consensus_dersimonian_laird', ...
                                 'consensus_mandel_paule'}))
            args = {nums(row{3}, ','), nums(row{4}, ',')};
        elseif strcmp(name, 'degree_of_equivalence_to_weighted_mean')
            args = {nums(row{3}, ','), nums(row{4}, ','), str2double(row{5})};
        else
            args = num2cell(nums(row{3}, ','));
        end
        if ~strcmp(row{6}, '-')
            field = regexprep(row{6}, '^InvalidInput:', '');
            expect_error(name, args, field);
        else
            check(name, feval(['ricemath.gum.' name], args{:}), nums(row{7}, ','), 1e-12, 'value');
        end
    end
end

%!test
%! % Given the reference rows, When replayed, Then each function agrees within tolerance.
%! test_conformity();

%!test
%! % Given the C header, When wrappers are listed, Then each C function has a wrapper.
%! root = pwd();
%! header = fileread(fullfile(root, 'capi', 'include', 'ricemath_gum.h'));
%! names = regexp(header, 'int32_t rm_gum_([a-z0-9_]+)\(', 'tokens');
%! header_names = cellfun(@(token) token{1}, names, 'UniformOutput', false);
%! gen_dir = fullfile(root, 'matlab', 'generated', '+ricemath', '+gum');
%! wrappers = dir(fullfile(gen_dir, '*.m'));
%! wrapper_names = regexprep({wrappers.name}, '[.]m$', '');
%! missing = {};
%! for k = 1:numel(names)
%!     name = names{k}{1};
%!     if is_number_form(name, header_names, wrapper_names)
%!         continue
%!     end
%!     if strcmp(name, 'error_kind') || strcmp(name, 'error_kind_name')
%!         continue
%!     end
%!     if exist(fullfile(gen_dir, [name '.m']), 'file') ~= 2
%!         missing{end + 1} = name;
%!     end
%! end
%! assert(isempty(missing), ['Missing in matlab/: ' strjoin(missing, ', ')]);

%!test
%! % Given the withdrawn score_class, When called, Then it returns an error and no value.
%! [value, err] = ricemath.gum.score_class(1, 9);
%! assert(isempty(value) && ~isempty(err));

%!test
%! % Given a plain C and MATLAB function, When forms are checked, Then they may be omitted.
%! for suffix = {'_f32', '_ratio', '_i64'}
%!     name = ['normal_cdf' suffix{1}];
%!     assert(is_number_form(name, {'normal_cdf'}, {'normal_cdf'}));
%!     assert(~is_number_form(name, {}, {'normal_cdf'}));
%!     assert(~is_number_form(name, {'normal_cdf'}, {}));
%! end
%! assert(~is_number_form('normal_cdf_other', {'normal_cdf'}, {'normal_cdf'}));
%! assert(~is_number_form('normal_cdf', {'normal_cdf'}, {'normal_cdf'}));

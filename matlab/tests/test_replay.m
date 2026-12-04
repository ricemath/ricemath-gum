function test_replay(errors_only)
    % TEST_REPLAY Replay every native R record through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        errors_only = false;
    end
    kinds = false(1, 3);
    count = 0;
    path = getenv('RICEMATH_GUM_RESULTS');
    assert(~isempty(path), 'RICEMATH_GUM_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), sprintf('\n'));
    source = fileread('wasm/src/lib.rs');
    names = regexp(source, 'c"([a-z_]+)"', 'tokens');
    names = cellfun(@(x) x{1}, names(1:43), 'UniformOutput', false);
    seen = false(2, numel(names));
    differences = 0;
    for line = 1:numel(lines) - 1
        if mod(line, 500) == 0
            fprintf('Replay line %d\n', line);
        end
        row = strsplit(lines{line}, sprintf('\t'));
        assert(numel(row) == 8 && strcmp(row{1}, 'R'));
        id = str2double(row{3});
        name = names{id + 1};
        single_precision = strcmp(row{2}, 'f32');
        seen(single_precision + 1, id + 1) = true;
        kind = mod(str2double(row{7}), 256);
        if errors_only && (kind == 0 || kinds(kind))
            continue
        end
        kinds = kinds | ((1:3) == kind);
        count = count + 1;
        args = replay_args(id, decode(row{5}), single_precision);
        [value, problem] = feval(['ricemath.gum.' name], args{:});
        [status, field] = replay_error(name, args, problem, errors_only);
        expected_status = str2double(row{7});
        if status > 0 && mod(status, 256) == mod(expected_status, 256)
            assert_position(status, field, name);
            status = expected_status;
        end
        if ~same_result(id, value, row{6}) || status ~= expected_status || ~strcmp(field, row{8})
            differences = differences + 1;
            if differences <= 10
                fprintf('Difference line %d %s: status %d/%d, field %s/%s\n', ...
                        line, name, status, expected_status, field, row{8});
            end
        end
    end
    fprintf('MATLAB replay: %d lines, %d differences\n', count, differences);
    assert(strcmp(lines{end}, sprintf('END %d', line)), 'END count mismatch');
    if errors_only
        assert(all(kinds));
        assert(differences == 0);
        return
    end
    seen(:, 18) = true; % Budget fixtures use models absent from the numbered ABI.
    assert(all(seen(:)), 'Every fixture-backed bound function must have a line');
    assert(differences == 0, 'Fixture replay differences');
end

function [status, field] = replay_error(name, args, problem, both_forms)
    % Check both public forms against the same caller-owned C detail record.
    status = 0;
    field = '-';
    if isempty(problem)
        return
    end
    status = problem.status;
    if ~isempty(problem.field)
        field = problem.field;
    end
    if both_forms
        assert(problem.set == 0 && ~isfield(problem, 'expected') && ~isfield(problem, 'found'));
        try
            feval(['ricemath.gum.' name], args{:});
            error('test:missing', 'Expected C status');
        catch caught
            assert(strcmp(caught.identifier, ['ricemath:gum:' problem.kind_name]));
            assert(strcmp(caught.message, problem.message));
        end
    end
end

function same = same_result(id, value, text)
    % Compare widened f32 and f64 values by bits, including NaN payloads.
    value = replay_result(id, value);
    words = {};
    expected = {};
    if ~isempty(value)
        words = cellstr(lower(dec2hex(typecast(double(value(:)), 'uint64'), 16)));
    end
    if ~strcmp(text, '-')
        expected = strsplit(text, ',');
    end
    same = isequal(words(:), expected(:));
end

function values = decode(text)
    % Decode raw slots before any conversion to single precision.
    values = [];
    if strcmp(text, '-')
        return
    end
    hex = char(strsplit(text, ','));
    words = bitor(bitshift(uint64(hex2dec(hex(:, 1:8))), 32), uint64(hex2dec(hex(:, 9:16))));
    values = reshape(typecast(words, 'double'), 1, []);
end

function [first, rest] = counted(values)
    % Consume a length-prefixed slice.
    n = values(1);
    first = values(2:n + 1);
    rest = values(n + 2:end);
end

function args = replay_args(id, a, narrow)
    % Adapt numbered layouts to the public MATLAB signatures.
    cast = @double;
    if narrow
        cast = @single;
    end
    raw = a;
    a = cast(a);
    switch id
        case 12
            args = {typecast(raw, 'uint64')};
            if narrow
                args{end + 1} = 'single';
            end
        case 13
            args = {a(2:end), a(1)};
        case 14
            args = {[a(2:4), a(1)]', typecast(raw(5), 'uint64')};
        case {8, 9, 10, 11, 21, 22, 23, 33, 34}
            [first, rest] = counted(a);
            args = {first, rest};
            if any(id == [9, 11, 23])
                [second, rest] = counted(rest);
                args = {first, second, rest};
            end
        case 24
            [first, rest] = counted(a(2:end));
            args = {first, a(1), rest};
        case {25, 36}
            args = {a(2:end), a(1)};
        case 37
            [estimate, rest] = counted(a(3:end));
            [covariance, rest] = counted(rest);
            args = {rest, a(1), estimate, covariance, a(2)};
        case {18, 19, 20}
            model = @(x) replay_model(x, a(1));
            args = {model, a(2:end)};
            if id == 19
                args = {model, a(4:end), a(2), a(3)};
            end
            if id == 20
                [x, u] = counted(a(2:end));
                args = {model, x, u};
            end
        case {15, 16, 31}
            args = monte_args(id, a, raw, cast);
        case 32
            args = {a};
        otherwise
            args = num2cell(a);
    end
end

function args = monte_args(id, a, raw, cast)
    % Keep callback models and random state local to one invocation.
    model = uint64(a(1));
    rng = typecast(raw(3), 'uint64');
    values = cast(zeros(1, raw(4)));
    if id == 31
        [mean, covariance] = counted(a(5:end));
        args = {model, mean, covariance, rng, a(2), values};
    else
        offset = 5 + (id == 16);
        distributions = reshape(a(offset + 1:end), 4, []);
        distributions = distributions([2, 3, 4, 1], :);
        args = {model, distributions, rng, a(2)};
        if id == 16
            args{end + 1} = a(5);
        end
        args{end + 1} = values;
    end
end

function out = replay_model(x, kind)
    % Evaluate sum, product and sum of squares using seeded Taylor coefficients.
    out = zeros(size(x, 1), 1, class(x));
    out(1) = kind == 1;
    for k = 1:size(x, 2)
        term = x(:, k);
        if kind == 1
            term = multiply(out, term);
        end
        if kind == 2
            term = multiply(term, term);
        end
        if kind == 1
            out = term;
        else
            out = out + term;
        end
    end
end

function out = multiply(left, right)
    % Truncated bivariate Taylor product, in the core coefficient order.
    powers = [0, 0; 1, 0; 0, 1; 2, 0; 1, 1; 0, 2; 3, 0; 2, 1; 1, 2; 0, 3];
    out = zeros(size(left), class(left));
    for i = 1:numel(left)
        for j = 1:numel(right)
            k = find(all(bsxfun(@eq, powers(1:numel(left), :), powers(i, :) + powers(j, :)), 2));
            if ~isempty(k)
                out(k) = out(k) + left(i) * right(j);
            end
        end
    end
end

function value = replay_result(id, value)
    % Flatten result records in the numbered reference order, excluding work buffers.
    if isempty(value)
        return
    end
    if isstruct(value)
        record = value;
        value = record.out;
        fields = fieldnames(record);
        for k = 2:numel(fields)
            if ~any(strcmp(fields{k}, {'values', 'work', 'x'}))
                value = [value; record.(fields{k})];
            end
        end
    end
    if any(id == [24, 25, 36])
        value = value(2:end);
    end
    if id == 19
        value = value(1:6);
    end
end

function assert_position(status, field, name)
    % Verify the C argument position independently from the numbered reference.
    header = fileread('capi/include/ricemath_gum.h');
    signature = regexp(header, ['int32_t rm_gum_' name '\(([^;]+)\);'], 'tokens', 'once');
    params = strsplit(signature{1}, ', ');
    params = cellfun(@(s) regexp(s, '[a-z_]+$', 'match', 'once'), params, 'UniformOutput', false);
    position = find(strcmp(params, field), 1);
    if isempty(position) && mod(status, 256) == 1
        position = find(strcmp(params, 'inputs') | strcmp(params, 'distribution'), 1);
    end
    expected = mod(status, 256);
    if ~isempty(position)
        expected = expected + 256 * position;
    end
    assert(status == expected, sprintf('%s field %s: C status %d expected %d', ...
                                      name, field, status, expected));
end

%!test
%! % Given native records, When replay runs, Then all bits, statuses and fields agree.
%! test_replay();

%!test
%! % Given no reference path, When replay runs, Then the missing variable is named.
%! saved = getenv('RICEMATH_GUM_RESULTS');
%! cleanup = onCleanup(@() setenv('RICEMATH_GUM_RESULTS', saved));
%! setenv('RICEMATH_GUM_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_GUM_RESULTS');

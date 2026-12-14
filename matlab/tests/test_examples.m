function test_examples()
    % TEST_EXAMPLES Run each function example of docs/matlab.md and compare its printed output.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    pattern = '- \*\*Example:\*\*\n\n  ```matlab\n(.*?)  ```\n\n  ```text\n(.*?)  ```';
    blocks = regexp(document, pattern, 'tokens');
    assert(numel(blocks) >= 40, 'Too few function examples in the page');
    for index = 1:numel(blocks)
        code = regexprep(blocks{index}{1}, '(^|\n)  ', '$1');
        expected = strtrim(regexprep(blocks{index}{2}, '(^|\n)  ', '$1'));
        actual = strtrim(evalc(code));
        assert(strcmp(actual, expected), ...
               sprintf('Example %d differs: expected "%s", got "%s"', index, expected, actual));
    end
end

%!test
%! % Given the function sections of the page, When each example runs,
%! % Then its output is the page text.
%! test_examples();

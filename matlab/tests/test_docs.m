function test_docs(document)
    % TEST_DOCS Check the runnable example, its output, and API discovery.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    block = regexp(document, '<!-- checked example -->\s*```matlab\n(.*?)```', ...
                   'tokens', 'once');
    assert(~isempty(block) && strcmp(block{1}, script), 'Example script differs from document');
    block = regexp(document, ...
                   '<!-- expected output of matlab/examples/example.m -->\s*```text\n(.*?)```', ...
                   'tokens', 'once');
    assert(~isempty(block), 'Missing expected output block');
    actual = evalc(script);
    expected = strsplit(block{1}, sprintf('\n'), 'CollapseDelimiters', false);
    lines = strsplit(actual, sprintf('\n'), 'CollapseDelimiters', false);
    assert(numel(lines) == numel(expected), 'Example output line count differs');
    for index = 1:numel(lines)
        assert(strcmp(lines{index}, expected{index}), ...
               sprintf('Example output line %d differs: expected "%s", got "%s"', ...
                       index, expected{index}, lines{index}));
    end
    [status, listed] = system(sprintf('python3 -I "%s" --list', ...
                                      fullfile(root, 'tools', 'matlab', 'gen_mex.py')));
    assert(status == 0);
    names = strsplit(strtrim(listed));
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.gum.' names{index} '('])), ...
               ['Missing documented function: ' names{index}]);
    end
end

%!test
%! % Given the document, When the example runs, Then code and every output line agree.
%! test_docs();

%!test
%! % Given changed documented output, When checked, Then failure names the output line.
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! offset = strfind(document, marker);
%! document = [document(1:offset - 1), ...
%!             strrep(document(offset:end), 'Combined uncertainty: ', 'Changed uncertainty: ')];
%! try
%!     test_docs(document);
%!     error('test:missing', 'Expected documentation drift');
%! catch caught
%!     assert(~isempty(strfind(caught.message, 'Example output line 1 differs')));
%! end

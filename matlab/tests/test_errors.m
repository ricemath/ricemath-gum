function test_errors()
    % TEST_ERRORS Verify that public wrappers return C errors without throwing.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input, when two outputs are requested, then details are returned.
%! [result, problem] = ricemath.gum.normal_quantile(-1);
%! assert(isempty(result));
%! assert(strcmp(problem.kind_name, 'invalid_input'));
%! assert(problem.status == 257);
%! assert(strcmp(problem.field, 'p'));
%! assert(~isempty(problem.reason));
%! assert(strcmp(problem.message, ['invalid input p: ' problem.reason]));

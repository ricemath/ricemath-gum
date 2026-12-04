function test_errors()
    % TEST_ERRORS Verify that public wrappers return C errors without throwing.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input, when two outputs are requested, then details are returned.
%! [result, problem] = ricemath.gum.normal_quantile(-1);
%! assert(isempty(result));
%! assert(strcmp(problem.kind_name, 'invalid_input'));
%! assert(problem.status == 257 && problem.position == 0);
%! assert(strcmp(problem.field, 'p'));
%! assert(~isempty(problem.reason));
%! assert(strcmp(problem.message, ['invalid input p: ' problem.reason]));

%!test
%! % Given successful scalar and vector calls, When two outputs run, Then err is empty.
%! [result, problem] = ricemath.gum.normal_cdf(0);
%! assert(~isempty(result) && isempty(problem));
%! [result, problem] = ricemath.gum.combined_standard_uncertainty(1, 1);
%! assert(~isempty(result) && isempty(problem));
%! [result, problem] = ricemath.gum.normal_quantile([.5, -1]);
%! assert(isempty(result) && strcmp(problem.field, 'p'));

%!test
%! % Given a vector length error, When either form runs, Then both preserve details.
%! [result, problem] = ricemath.gum.combined_standard_uncertainty([1, 2], 1);
%! assert(isempty(result) && strcmp(problem.field, 'u'));
%! assert(problem.set == 0 && ~isfield(problem, 'found'));
%! try
%!     ricemath.gum.combined_standard_uncertainty([1, 2], 1);
%!     error('test:missing', 'Expected rejection');
%! catch caught
%!     assert(strcmp(caught.identifier, ['ricemath:gum:' problem.kind_name]));
%!     assert(strcmp(caught.message, problem.message));
%! end

%!test
%! % Given fixture errors of all three kinds, When both forms run, Then details agree.
%! test_replay(true);

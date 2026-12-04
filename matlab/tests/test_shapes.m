% Slice and callback bindings: Given real vectors, When called, Then Rust bits agree.
% Copyright (c) 2026 Kevin J. Rice

%!test
%! assert(exist('ricemath.gum.combined_standard_uncertainty', 'file') > 0);
%! assert(ricemath.gum.combined_standard_uncertainty([3, 4], [1; 1]), 5);

%!test
%! try
%!     ricemath.gum.combined_standard_uncertainty([1, 2], 1);
%!     error('test:missing', 'Expected length failure');
%! catch problem
%!     assert(problem.identifier, 'ricemath:gum:invalid_input');
%! end

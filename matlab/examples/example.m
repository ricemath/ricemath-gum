% Example of measurement uncertainty with the local MATLAB/Octave binding.
% Copyright (c) 2026 Kevin J. Rice
combined = ricemath.gum.combined_standard_uncertainty([3, 2], [0.1, 0.2]);
fprintf('Combined uncertainty: %.12g\n', combined);
fprintf('Normal probability: %.12g\n', ricemath.gum.normal_cdf(1));
fprintf('Coverage factor: %.12g\n', ricemath.gum.coverage_factor(0.95, Inf));
evaluation = ricemath.gum.type_a_evaluation([1, 2, 3]);
fprintf('Mean and standard uncertainty: %.12g %.12g\n', evaluation(1), evaluation(3));
fprintf('Rectangular uncertainty: %.12g\n', ricemath.gum.type_b_rectangular(2));
[result, problem] = ricemath.gum.normal_quantile(-1);
fprintf('Error: %s (%s), empty result: %.12g\n', ...
        problem.kind_name, problem.field, isempty(result));

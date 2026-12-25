function failures = run_tests()
    % RUN_TESTS Run the MATLAB/Octave binding tests and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'quiet');
        failures = failures + total - passed;
        if passed < total
            % Name the failing file in the log, then rerun it verbosely so the message is printed.
            fprintf('FAILED %s: %d of %d tests passed\n', files(index).name, passed, total);
            test(fullfile(files(index).folder, files(index).name), 'verbose');
        end
    end
end

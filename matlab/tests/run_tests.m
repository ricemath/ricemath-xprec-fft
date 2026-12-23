function failures = run_tests()
    % RUN_TESTS  Run the %! tests of every test_*.m file in this folder.
    %
    %   failures = run_tests()
    %
    % Outputs:
    %   failures - number of failed test blocks (count); zero means success.
    % Errors:
    %   None. A test file that cannot run counts as one failure.
    %
    % Copyright (c) 2026 Kevin J. Rice
    folder = fileparts(mfilename('fullpath'));
    files = dir(fullfile(folder, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        name = files(k).name(1:end - 2);
        try
            [passed, total] = test(name, 'quiet');
            failures = failures + (total - passed);
            printf('%s: %d of %d passed\n', name, passed, total);
        catch err
            failures = failures + 1;
            printf('%s: error %s\n', name, err.message);
        end
    end
    printf('failures: %d\n', failures);
end

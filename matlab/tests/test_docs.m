function test_docs()
    % TEST_DOCS  Tests that docs/matlab.md matches the example script (run by run_tests).
    %
    %   run_tests()
    %
    % Copyright (c) 2026 Kevin J. Rice
    error('test_docs holds only %! test blocks; run it with run_tests');
end

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('run_tests'))));
%!endfunction

%!function [script, expected] = doc_blocks(doc)
%!  marker = '<!-- expected output of matlab/examples/example.m -->';
%!  at = strfind(doc, marker);
%!  assert(numel(at) == 1, 'the marker must appear once in docs/matlab.md');
%!  before = doc(1:at - 1);
%!  opens = strfind(before, "```matlab\n");
%!  assert(!isempty(opens), 'no matlab block before the marker');
%!  body = before(opens(end) + numel("```matlab\n"):end);
%!  script = body(1:strfind(body, "\n```") - 1);
%!  after = doc(at + numel(marker):end);
%!  start = strfind(after, "```text\n");
%!  assert(!isempty(start), 'no text block after the marker');
%!  body = after(start(1) + numel("```text\n"):end);
%!  expected = body(1:strfind(body, "\n```") - 1);
%!endfunction

%!test
%! root = repo_root();
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! [script, expected] = doc_blocks(doc);
%! file = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! assert(strtrim(script), strtrim(file), ...
%!        'the matlab block differs from matlab/examples/example.m');

%!test
%! root = repo_root();
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! [~, expected] = doc_blocks(doc);
%! old = path();
%! restore = onCleanup(@() path(old));
%! addpath(fullfile(root, 'matlab', 'examples'));
%! got = evalc('example');
%! want_lines = strsplit(strtrim(expected), "\n");
%! got_lines = strsplit(strtrim(got), "\n");
%! for k = 1:min(numel(want_lines), numel(got_lines))
%!   message = sprintf('output line %d differs: got "%s", document has "%s"', ...
%!                     k, got_lines{k}, want_lines{k});
%!   assert(got_lines{k}, want_lines{k}, message);
%! end
%! assert(numel(got_lines), numel(want_lines), 'the number of output lines differs');

%!test
%! root = repo_root();
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! names = ricemath_xprecfft_call('functions');
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   section = ['### `' names{k} '`'];
%!   assert(!isempty(strfind(doc, section)), ['docs/matlab.md has no section ' names{k}]);
%!   export = ['rm_xprecfft_' names{k}];
%!   if !any(strcmp(names{k}, {'functions', 'version'}))
%!     assert(!isempty(strfind(doc, export)), ['docs/matlab.md does not name ' export]);
%!   end
%! end

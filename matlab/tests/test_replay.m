function test_replay()
    % TEST_REPLAY  Replay of the fixture rows through the wrappers (run by run_tests).
    %
    %   run_tests()
    %
    % The expected bits come from the Rust results file that the gate writes (the example
    % fixture_results); its path is in RICEMATH_XPREC_FFT_RESULTS.
    %
    % Copyright (c) 2026 Kevin J. Rice
    error('test_replay holds only %! test blocks; run it with run_tests');
end

%!function lines = result_lines()
%!  file = getenv('RICEMATH_XPREC_FFT_RESULTS');
%!  if isempty(file)
%!    error('RICEMATH_XPREC_FFT_RESULTS is not set: run the gate');
%!  end
%!  lines = strsplit(strtrim(fileread(file)), "\n");
%!endfunction

%!function value = hex_to_double(text)
%!  bytes = uint8(hex2dec(reshape(text, 2, [])'));
%!  value = typecast(bytes(end:-1:1)', 'double');
%!endfunction

%!function [args, results] = parse_row(fields)
%!  % A slice is n and its length, then its elements; i is an integer; else 16 hex digits.
%!  args = parse_list(strsplit(fields{5}, ','));
%!  results = parse_list(strsplit(fields{6}, ','));
%!endfunction

%!function items = parse_list(tokens)
%!  items = {};
%!  k = 1;
%!  while k <= numel(tokens)
%!    token = tokens{k};
%!    if strcmp(token, '-')
%!      k = k + 1;
%!    elseif token(1) == 'n'
%!      count = str2double(token(2:end));
%!      slice = zeros(1, count);
%!      for j = 1:count
%!        slice(j) = hex_to_double(tokens{k + j});
%!      end
%!      items{end + 1} = slice;
%!      k = k + count + 1;
%!    elseif token(1) == 'i'
%!      items{end + 1} = str2double(token(2:end));
%!      k = k + 1;
%!    else
%!      items{end + 1} = hex_to_double(token);
%!      k = k + 1;
%!    end
%!  end
%!endfunction

%!function dd = to_dd(values)
%!  parts = reshape(values, 2, [])';
%!  dd = struct('hi', parts(:, 1), 'lo', parts(:, 2));
%!endfunction

%!function z = to_complex(values)
%!  parts = reshape(values, 4, [])';
%!  z = struct('re', struct('hi', parts(:, 1), 'lo', parts(:, 2)), ...
%!             'im', struct('hi', parts(:, 3), 'lo', parts(:, 4)));
%!endfunction

%!function flat = from_dd(dd)
%!  flat = reshape([dd.hi(:)'; dd.lo(:)'], 1, []);
%!endfunction

%!function flat = from_complex(z)
%!  flat = reshape([z.re.hi(:)'; z.re.lo(:)'; z.im.hi(:)'; z.im.lo(:)'], 1, []);
%!endfunction

%!function [flat, err] = run_row(name, a)
%!  % Call the public wrapper in the two-output form; flat is the result as the R line lists it.
%!  w = str2func(['ricemath.xprecfft.' name]);
%!  switch name
%!    case {'add', 'sub', 'mul', 'div'}
%!      [r, err] = w(to_dd([a{1}, a{2}]), to_dd([a{3}, a{4}]));
%!      if isempty(err), flat = from_dd(r); end
%!    case 'sqrt'
%!      [r, err] = w(to_dd([a{1}, a{2}]));
%!      if isempty(err), flat = from_dd(r); end
%!    case 'unit'
%!      [r, err] = w(a{1}, a{2});
%!      if isempty(err), flat = from_complex(r); end
%!    case 'dft'
%!      [r, err] = ricemath.xprecfft.fft(to_complex(a{2}), a{1});
%!      if isempty(err), flat = from_complex(r); end
%!    case 'rfft'
%!      [r, err] = w(to_dd(a{1}));
%!      if isempty(err), flat = from_complex(r); end
%!    case 'convolve'
%!      [r, err] = w(to_dd(a{1}), to_dd(a{2}));
%!      if isempty(err), flat = from_dd(r); end
%!    case 'czt'
%!      [r, err] = w(to_complex(a{4}), a{1}, a{2}, a{3});
%!      if isempty(err), flat = from_complex(r); end
%!    case 'deconvolve'
%!      [r, factor, err] = w(to_dd(a{1}), to_dd(a{2}));
%!      if isempty(err), flat = [from_dd(r), factor(:)']; end
%!    otherwise
%!      error('no replay adapter for %s', name);
%!  end
%!endfunction

%!function ok = same_bits(got, want)
%!  ok = numel(got) == numel(want);
%!  ok = ok && isequal(typecast(got(:)', 'uint8'), typecast(want(:)', 'uint8'));
%!endfunction

%!test
%! % Unset variable: the failure message names it.
%! saved = getenv('RICEMATH_XPREC_FFT_RESULTS');
%! setenv('RICEMATH_XPREC_FFT_RESULTS', '');
%! try
%!   result_lines();
%!   failed = '';
%! catch caught
%!   failed = caught.message;
%! end
%! setenv('RICEMATH_XPREC_FFT_RESULTS', saved);
%! assert(!isempty(strfind(failed, 'RICEMATH_XPREC_FFT_RESULTS')));

%!test
%! % Every R line: same status, bits and detail field through the wrappers.
%! started = tic();
%! lines = result_lines();
%! replayed = 0;
%! ended = -1;
%! names = {};
%! diffs = {};
%! for k = 1:numel(lines)
%!   fields = strsplit(lines{k}, "\t");
%!   if strncmp(fields{1}, 'END', 3)
%!     ended = str2double(fields{1}(4:end));
%!     continue
%!   end
%!   if !strcmp(fields{1}, 'R')
%!     continue
%!   end
%!   name = strtok(fields{4}, ':');
%!   [args, want] = parse_row(fields);
%!   [flat, err] = run_row(name, args);
%!   status = str2double(fields{7});
%!   detail = fields{8};
%!   replayed = replayed + 1;
%!   names{end + 1} = name;
%!   if status == 0
%!     good = isempty(err) && strcmp(detail, '-') && same_bits(flat, [want{:}]);
%!   else
%!     good = !isempty(err) && err.status == status;
%!     good = good && (strcmp(detail, '-') || isfield(err, detail));
%!   end
%!   if !good
%!     diffs{end + 1} = sprintf('line %d, function %s', k, name);
%!   end
%! end
%! printf('replayed %d lines, END %d, %d differences, %.1f s\n', ...
%!        replayed, ended, numel(diffs), toc(started));
%! for k = 1:min(10, numel(diffs))
%!   printf('difference: %s\n', diffs{k});
%! end
%! assert(numel(diffs), 0);
%! assert(replayed, ended);
%! % Every function that has fixtures has a line; the others are listed here and the list is fixed.
%! wrappers = setdiff(ricemath.xprecfft.functions(), {'version', 'functions'});
%! replay_names = strrep(unique(names), 'dft', 'fft');
%! assert(all(ismember(replay_names, wrappers)));
%! unbound = {'amplitude_phase_uncertainty', 'convolve_scratch_len', 'convolve_u', ...
%!            'czt_scratch_len', 'czt_u', 'deconvolve_scratch_len', 'deconvolve_u', ...
%!            'fft_scratch_len', 'fft_u', 'from', 'hi', 'irfft', 'is_finite', 'lo', 'neg', ...
%!            'new', 'rfft_u'};
%! assert(sort(setdiff(wrappers(:)', replay_names(:)')), sort(unbound));

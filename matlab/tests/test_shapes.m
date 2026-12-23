function test_shapes()
    % TEST_SHAPES  Tests of the wrappers with slice and buffer arguments (run by run_tests).
    %
    %   run_tests()
    %
    % The replay tests use the Rust results file that the gate writes (the example
    % fixture_results); its path is in RICEMATH_XPREC_FFT_RESULTS. Those rows hold the bits of
    % one run of the Rust function. The exact-integer tests have inputs whose results are
    % integers and powers of two, so the Rust result is known without a run.
    %
    % Copyright (c) 2026 Kevin J. Rice
    error('test_shapes holds only %! test blocks; run it with run_tests');
end

%!function bits = hex_to_double(text)
%!  bytes = uint8(hex2dec(reshape(text, 2, [])'));
%!  bits = typecast(bytes(end:-1:1)', 'double');
%!endfunction

%!function ok = same_bits(got, want)
%!  ok = isequal(typecast(got(:)', 'uint8'), typecast(want(:)', 'uint8'));
%!endfunction

%!function rows = replay_rows(name)
%!  file = getenv('RICEMATH_XPREC_FFT_RESULTS');
%!  assert(!isempty(file), 'RICEMATH_XPREC_FFT_RESULTS is not set');
%!  lines = strsplit(fileread(file), "\n");
%!  rows = {};
%!  for k = 1:numel(lines)
%!    fields = strsplit(lines{k}, "\t");
%!    if numel(fields) == 8 && strncmp(fields{4}, [name ':'], numel(name) + 1)
%!      rows{end + 1} = {strsplit(fields{5}, ','), strsplit(fields{6}, ','), fields{7}};
%!    end
%!  end
%!  assert(!isempty(rows), 'no replay row for %s', name);
%!endfunction

%!function values = parse_args(tokens)
%!  % A slice is n<count> and its flat doubles; i<value> is an integer; else a double.
%!  values = {};
%!  k = 1;
%!  while k <= numel(tokens)
%!    token = tokens{k};
%!    if token(1) == 'n'
%!      count = str2double(token(2:end));
%!      items = zeros(count, 1);
%!      for j = 1:count
%!        items(j) = hex_to_double(tokens{k + j});
%!      end
%!      values{end + 1} = items;
%!      k = k + count + 1;
%!    elseif token(1) == 'i'
%!      values{end + 1} = str2double(token(2:end));
%!      k = k + 1;
%!    else
%!      values{end + 1} = hex_to_double(token);
%!      k = k + 1;
%!    end
%!  end
%!endfunction

%!function flat = parse_result(tokens)
%!  flat = zeros(numel(tokens), 1);
%!  for k = 1:numel(tokens)
%!    flat(k) = hex_to_double(tokens{k});
%!  end
%!endfunction

%!function dd = to_dd(flat)
%!  dd = struct('hi', flat(1:2:end), 'lo', flat(2:2:end));
%!endfunction

%!function cx = to_cx(flat)
%!  cx = struct('re', struct('hi', flat(1:4:end), 'lo', flat(2:4:end)), ...
%!              'im', struct('hi', flat(3:4:end), 'lo', flat(4:4:end)));
%!endfunction

%!function flat = from_dd(dd)
%!  flat = zeros(2 * numel(dd.hi), 1);
%!  flat(1:2:end) = dd.hi;
%!  flat(2:2:end) = dd.lo;
%!endfunction

%!function flat = from_cx(cx)
%!  flat = zeros(4 * numel(cx.re.hi), 1);
%!  flat(1:4:end) = cx.re.hi;
%!  flat(2:4:end) = cx.re.lo;
%!  flat(3:4:end) = cx.im.hi;
%!  flat(4:4:end) = cx.im.lo;
%!endfunction

%!test
%! % rfft replays the Rust bits of every fixture row.
%! rows = replay_rows('rfft');
%! for k = 1:numel(rows)
%!   args = parse_args(rows{k}{1});
%!   got = ricemath.xprecfft.rfft(to_dd(args{1}));
%!   assert(same_bits(from_cx(got), parse_result(rows{k}{2})));
%!   assert(size(got.re.hi, 2), 1);
%! end

%!test
%! % convolve replays the Rust bits of every fixture row; the result is a column.
%! rows = replay_rows('convolve');
%! for k = 1:numel(rows)
%!   args = parse_args(rows{k}{1});
%!   got = ricemath.xprecfft.convolve(to_dd(args{1}), to_dd(args{2}));
%!   assert(same_bits(from_dd(got), parse_result(rows{k}{2})));
%!   assert(numel(got.hi), numel(args{1}) / 2 + numel(args{2}) / 2 - 1);
%! end

%!test
%! % czt replays the Rust bits; the arguments are start, step, count, samples.
%! rows = replay_rows('czt');
%! for k = 1:numel(rows)
%!   args = parse_args(rows{k}{1});
%!   got = ricemath.xprecfft.czt(to_cx(args{4}), args{1}, args{2}, args{3});
%!   assert(same_bits(from_cx(got), parse_result(rows{k}{2})));
%!   assert(numel(got.re.hi), args{3});
%! end

%!test
%! % deconvolve replays the Rust bits of the result and of the factor (the last number).
%! rows = replay_rows('deconvolve');
%! for k = 1:numel(rows)
%!   args = parse_args(rows{k}{1});
%!   [got, factor] = ricemath.xprecfft.deconvolve(to_dd(args{1}), to_dd(args{2}));
%!   want = parse_result(rows{k}{2});
%!   assert(same_bits(from_dd(got), want(1:end - 1)));
%!   assert(same_bits(factor, want(end)));
%! end

%!test
%! % fft of 1 2 3 4: the results are exact integers (unit roots of order 4 are exact).
%! x = struct('re', struct('hi', [1; 2; 3; 4], 'lo', zeros(4, 1)), 'im', zeros(4, 1));
%! got = ricemath.xprecfft.fft([1; 2; 3; 4], -1);
%! assert(got.re.hi, [10; -2; -2; -2]);
%! assert(got.im.hi, [0; 2; 0; -2]);
%! assert(got.re.lo, zeros(4, 1));
%! assert(got.im.lo, zeros(4, 1));
%! back = ricemath.xprecfft.fft(got, 1);
%! assert(back.re.hi, [1; 2; 3; 4]);
%! assert(back.im.hi, zeros(4, 1));
%! row = ricemath.xprecfft.fft([1 2 3 4], -1);
%! assert(size(row.re.hi), [4 1]);

%!test
%! % irfft inverts rfft for an even and an odd length; a complex vector is a valid input.
%! half = ricemath.xprecfft.rfft([1; 2; 3; 4]);
%! assert(half.re.hi, [10; -2; -2]);
%! assert(half.im.hi, [0; 2; 0]);
%! back = ricemath.xprecfft.irfft(half, 4);
%! assert(back.hi, [1; 2; 3; 4]);
%! assert(back.lo, zeros(4, 1));
%! odd = ricemath.xprecfft.irfft(ricemath.xprecfft.rfft([4; 0; 0]), 3);
%! assert(abs(odd.hi - [4; 0; 0]) < 1e-30);
%! one = ricemath.xprecfft.irfft([6 + 0i; 0 + 0i], 2);
%! assert(one.hi, [3; 3]);

%!test
%! % The _u forms give the value bits of the plain forms and zero variance for zero deviation.
%! x = [1; 2; 3; 4];
%! zero = struct('re', zeros(4, 1), 'im', zeros(4, 1));
%! [value, variance] = ricemath.xprecfft.fft_u(x, -1, zero);
%! plain = ricemath.xprecfft.fft(x, -1);
%! assert(same_bits(from_cx(value), from_cx(plain)));
%! assert(variance.re, zeros(4, 1));
%! assert(variance.cov, zeros(4, 1));
%! [value, variance] = ricemath.xprecfft.rfft_u(x, struct('re', 0, 'im', 0));
%! plain = ricemath.xprecfft.rfft(x);
%! assert(same_bits(from_cx(value), from_cx(plain)));
%! assert(variance.re, zeros(3, 1));
%! [value, variance] = ricemath.xprecfft.convolve_u(x, [1; 1], 0, 0);
%! plain = ricemath.xprecfft.convolve(x, [1; 1]);
%! assert(same_bits(from_dd(value), from_dd(plain)));
%! assert(variance, zeros(5, 1));
%! [value, variance] = ricemath.xprecfft.czt_u([1; 2; 3], 0, 0.25, 0 + 0i, 4);
%! plain = ricemath.xprecfft.czt([1; 2; 3], 0, 0.25, 4);
%! assert(same_bits(from_cx(value), from_cx(plain)));
%! assert(variance.im, zeros(4, 1));
%! h = [2; 1; 0; 0];
%! [value, variance, factor] = ricemath.xprecfft.deconvolve_u(x, h, 0);
%! [plain, plain_factor] = ricemath.xprecfft.deconvolve(x, h);
%! assert(same_bits(from_dd(value), from_dd(plain)));
%! assert(same_bits(factor, plain_factor));
%! assert(variance, zeros(4, 1));

%!test
%! % A nonzero deviation gives variance: the DC term of an FFT sums four equal variances.
%! [~, variance] = ricemath.xprecfft.fft_u([1; 2; 3; 4], -1, struct('re', 0.5, 'im', 0));
%! assert(variance.re(1), 1, 1e-12);
%! assert(all(variance.re >= 0));
%! assert(size(variance.re), [4 1]);
%! [~, variance] = ricemath.xprecfft.convolve_u([1; 2], [3; 4], [0.1; 0.1], 0.2);
%! assert(size(variance), [3 1]);
%! assert(all(variance > 0));

%!test
%! % The convolution length rule: a plus b minus one; a one-sample input is allowed.
%! got = ricemath.xprecfft.convolve([1 2 3], 2);
%! assert(got.hi, [2; 4; 6]);
%! got = ricemath.xprecfft.czt([1 0 0 0], 0, 0.25, 6);
%! assert(numel(got.re.hi), 6);
%! assert(got.re.hi, ones(6, 1));

%!test
%! % Every wrapper is in the gateway list.
%! names = {'fft', 'rfft', 'irfft', 'fft_u', 'rfft_u', 'convolve', 'convolve_u', 'czt', ...
%!          'czt_u', 'deconvolve', 'deconvolve_u'};
%! gateway = ricemath.xprecfft.functions();
%! for k = 1:numel(names)
%!   assert(any(strcmp(gateway, names{k})), names{k});
%! end

%!test
%! % A bad length throws ricemath:xprecfft:length from each of the 11 wrappers: the parts of
%! % the first argument differ in length.
%! bad = struct('hi', [1; 2; 3; 4], 'lo', [0; 0; 0]);
%! badc = struct('re', bad, 'im', bad);
%! calls = {@() ricemath.xprecfft.fft(badc, -1), ...
%!          @() ricemath.xprecfft.rfft(bad), ...
%!          @() ricemath.xprecfft.irfft(badc, 6), ...
%!          @() ricemath.xprecfft.fft_u(badc, -1, 0), ...
%!          @() ricemath.xprecfft.rfft_u(bad, 0), ...
%!          @() ricemath.xprecfft.convolve(bad, 1), ...
%!          @() ricemath.xprecfft.convolve_u(bad, 1, 0, 0), ...
%!          @() ricemath.xprecfft.czt(badc, 0, 0.25, 4), ...
%!          @() ricemath.xprecfft.czt_u(badc, 0, 0.25, 0, 4), ...
%!          @() ricemath.xprecfft.deconvolve(bad, [1; 1; 1; 1]), ...
%!          @() ricemath.xprecfft.deconvolve_u(bad, [1; 1; 1; 1], 0)};
%! for k = 1:numel(calls)
%!   id = '';
%!   try
%!     calls{k}();
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:xprecfft:length', sprintf('wrapper %d', k));
%! end

%!test
%! % The C library reports a wrong length: a deviation list of the wrong size, a kernel of
%! % another length, and a half spectrum that does not match the output length.
%! calls = {@() ricemath.xprecfft.fft_u([1; 2; 3; 4], -1, [1; 1]), ...
%!          @() ricemath.xprecfft.rfft_u([1; 2; 3; 4], [1; 1]), ...
%!          @() ricemath.xprecfft.convolve_u([1; 2; 3], [1; 2], [1; 1], 0), ...
%!          @() ricemath.xprecfft.czt_u([1; 2; 3], 0, 0.25, [1; 1], 4), ...
%!          @() ricemath.xprecfft.deconvolve([1; 2; 3; 4], [1; 1; 1]), ...
%!          @() ricemath.xprecfft.deconvolve_u([1; 2; 3; 4], [1; 1; 1; 1], [1; 1]), ...
%!          @() ricemath.xprecfft.irfft([1; 2; 3], 10)};
%! for k = 1:numel(calls)
%!   id = '';
%!   try
%!     calls{k}();
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:xprecfft:length', sprintf('call %d', k));
%! end

%!error id=ricemath:xprecfft:invalid_input ricemath.xprecfft.fft(zeros(0, 1), -1)

%!error id=ricemath:xprecfft:invalid_input ricemath.xprecfft.fft([1 2; 3 4], -1)

%!error id=ricemath:xprecfft:invalid_input ricemath.xprecfft.fft([1 2 3 4], 0.5)

%!error id=ricemath:xprecfft:invalid_input ricemath.xprecfft.czt([1 2 3], 0, 0.25, -1)

%!error id=ricemath:xprecfft:invalid_input ricemath.xprecfft.convolve('ab', [1 2])

%!error id=ricemath:xprecfft:invalid_input ricemath.xprecfft.convolve(struct('x', 1), [1 2])

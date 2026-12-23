function test_part1()
    % TEST_PART1  Tests of the MEX gateway and the generated wrappers (run by run_tests).
    %
    %   run_tests()
    %
    % The expected bits of the replay tests come from the Rust results file that the gate writes
    % (the example fixture_results); the path is in RICEMATH_XPREC_FFT_RESULTS.
    %
    % Copyright (c) 2026 Kevin J. Rice
    error('test_part1 holds only %! test blocks; run it with run_tests');
end

%!function bits = hex_to_double(text)
%!  bytes = uint8(hex2dec(reshape(text, 2, [])'));
%!  bits = typecast(bytes(end:-1:1)', 'double');
%!endfunction

%!function ok = same_bits(got, want)
%!  ok = isequal(typecast(got, 'uint8'), typecast(want, 'uint8'));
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

%!function values = parse_list(tokens)
%!  values = zeros(1, numel(tokens));
%!  for k = 1:numel(tokens)
%!    if tokens{k}(1) == 'i'
%!      values(k) = str2double(tokens{k}(2:end));
%!    else
%!      values(k) = hex_to_double(tokens{k});
%!    end
%!  end
%!endfunction

%!function dd = to_dd(values)
%!  dd = struct('hi', values(1), 'lo', values(2));
%!endfunction

%!test
%! % Double-double arithmetic: add, div and sqrt replay the Rust bits.
%! names = {'add', 'div'};
%! for n = 1:2
%!   rows = replay_rows(names{n});
%!   for k = 1:min(numel(rows), 12)
%!     args = parse_list(rows{k}{1});
%!     want = parse_list(rows{k}{2});
%!     got = ricemath.xprecfft.(names{n})(to_dd(args(1:2)), to_dd(args(3:4)));
%!     assert(str2double(rows{k}{3}), 0);
%!     assert(same_bits(got.hi, want(1)) && same_bits(got.lo, want(2)));
%!   end
%! end
%! rows = replay_rows('sqrt');
%! for k = 1:min(numel(rows), 12)
%!   args = parse_list(rows{k}{1});
%!   want = parse_list(rows{k}{2});
%!   got = ricemath.xprecfft.sqrt(to_dd(args));
%!   assert(same_bits(got.hi, want(1)) && same_bits(got.lo, want(2)));
%! end

%!test
%! % Roots of unity (another module): the nested complex struct keeps the C field names.
%! rows = replay_rows('unit');
%! for k = 1:min(numel(rows), 12)
%!   args = parse_list(rows{k}{1});
%!   want = parse_list(rows{k}{2});
%!   got = ricemath.xprecfft.unit(args(1), args(2));
%!   have = [got.re.hi, got.re.lo, got.im.hi, got.im.lo];
%!   assert(same_bits(have, want));
%! end

%!test
%! % A scratch length is a whole number from the C library.
%! out = ricemath.xprecfft.fft_scratch_len(8);
%! assert(isscalar(out) && out >= 0 && out == fix(out));

%!test
%! % Broadcast keeps the input shape; a scalar broadcasts against an array.
%! x = ricemath.xprecfft.from(reshape(1:6, 2, 3));
%! assert(size(x.hi), [2 3]);
%! assert(size(x.lo), [2 3]);
%! y = ricemath.xprecfft.add(x, ricemath.xprecfft.from(2));
%! assert(size(y.hi), [2 3]);
%! z = ricemath.xprecfft.unit(0:3, 4);
%! assert(size(z.re.hi), [1 4]);

%!error id=ricemath:xprecfft:length ricemath.xprecfft.unit(1:3, 1:4)

%!error id=ricemath:xprecfft:invalid_input ricemath.xprecfft.unit(-1, 4)

%!error id=ricemath:xprecfft:invalid_input ricemath.xprecfft.from('a')

%!test
%! % The version of the gateway is the version of Cargo.toml.
%! root = fullfile(fileparts(which('test_part1')), '..', '..');
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tokens = regexp(text, '^version = "([^"]*)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.xprecfft.version(), tokens{1});

%!test
%! % Every bound function of the generator has a wrapper and a gateway entry.
%! root = fullfile(fileparts(which('test_part1')), '..', '..');
%! script = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, text] = system(['python3 -I ' script ' --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! assert(numel(names) > 0);
%! gateway = ricemath.xprecfft.functions();
%! folder = fullfile(root, 'matlab', 'generated', '+ricemath', '+xprecfft');
%! for k = 1:numel(names)
%!   assert(exist(fullfile(folder, [names{k} '.m']), 'file'), 2);
%!   assert(any(strcmp(gateway, names{k})));
%! end

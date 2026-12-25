% EXAMPLE  Typical calls of ricemath.xprecfft and one error in the two-output form.
%
%   run('matlab/examples/example.m')
%
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.xprecfft.from(0.1);
y = ricemath.xprecfft.add(x, x);
fprintf('add: hi=%.12g lo=%.12g\n', y.hi, y.lo);
r = ricemath.xprecfft.sqrt(ricemath.xprecfft.from(2));
fprintf('sqrt: hi=%.12g\n', r.hi);
n = ricemath.xprecfft.fft_scratch_len(8);
fprintf('fft_scratch_len(8): %.12g\n', n);
f = ricemath.xprecfft.fft([1 2 3 4], -1);
fprintf('fft re: %.12g %.12g %.12g %.12g\n', f.re.hi);
c = ricemath.xprecfft.convolve([1 2 3], [1 1]);
fprintf('convolve: %.12g %.12g %.12g %.12g\n', round(c.hi * 1e9) / 1e9 + 0);
[~, err] = ricemath.xprecfft.sqrt(struct('hi', -1, 'lo', 0));
fprintf('error: %s (%s)\n', err.kind_name, err.reason);

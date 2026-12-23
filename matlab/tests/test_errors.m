function test_errors()
    % TEST_ERRORS  Tests of the two output forms for a C status (run by run_tests).
    %
    %   run_tests()
    %
    % The fixtures hold no row with a C status, so the kinds come from invalid calls.
    %
    % Copyright (c) 2026 Kevin J. Rice
    error('test_errors holds only %! test blocks; run it with run_tests');
end

%!test
%! % invalid_input with a detail field: the one-output form throws, the two-output form does not.
%! try
%!   ricemath.xprecfft.sqrt(ricemath.xprecfft.from(-1));
%!   assert(false, 'no error');
%! catch caught
%!   assert(caught.identifier, 'ricemath:xprecfft:invalid_input');
%!   assert(!isempty(strfind(caught.message, 'argument self')));
%! end
%! [r, err] = ricemath.xprecfft.sqrt(ricemath.xprecfft.from(-1));
%! assert(r, []);
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.name, 'self');
%! assert(err.reason, 'must not be negative');
%! assert(!isempty(strfind(err.message, 'must not be negative')));

%!test
%! % A success gives err = [] in the two-output form.
%! [r, err] = ricemath.xprecfft.sqrt(ricemath.xprecfft.from(4));
%! assert(r.hi, 2);
%! assert(err, []);

%!test
%! % length: the arrays have different sizes.
%! [r, err] = ricemath.xprecfft.unit(1:3, 1:4);
%! assert(r, []);
%! assert(err.status, 2);
%! assert(err.kind_name, 'length');
%! assert(isfield(err, 'message') && !isfield(err, 'name'));

%!error id=ricemath:xprecfft:length ricemath.xprecfft.unit(1:3, 1:4)

%!test
%! % A multi-output function puts err after its own outputs.
%! [out, factor, err] = ricemath.xprecfft.deconvolve([1; 2], [0; 0]);
%! assert(out, []);
%! assert(factor, []);
%! assert(err.status, 1);
%! assert(err.name, 'h');

%!test
%! % The detail field of a slice function.
%! [r, err] = ricemath.xprecfft.convolve([], 1);
%! assert(r, []);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.name, 'a');
%! [r, err] = ricemath.xprecfft.fft(struct('re', [1; 2; 3], 'im', [0; 0; 0]), 2);
%! assert(err.name, 'direction');

%!error id=ricemath:xprecfft:invalid_input ricemath.xprecfft.from('a')

function out = fft_scratch_len(n)
    % FFT_SCRATCH_LEN  Return the scratch length (complex elements) for an FFT of size n.
    %
    %   out = ricemath.xprecfft.fft_scratch_len(n)
    %
    % Inputs:
    %   n - non-negative integer array (at most 2^53) (count).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - real array with the shape of the inputs.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('fft_scratch_len', n);
end

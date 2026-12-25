function [out, err] = fft_scratch_len(n)
    % FFT_SCRATCH_LEN  Return the scratch length (complex elements) for an FFT of size n.
    %
    %   out = ricemath.xprecfft.fft_scratch_len(n)
    %   [out, err] = ricemath.xprecfft.fft_scratch_len(n)
    %
    % Inputs:
    %   n - non-negative integer array (at most 2^53) (count).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - real array with the shape of the inputs.
    %   err - only in the form with two outputs: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'fft_scratch_len', n);
end

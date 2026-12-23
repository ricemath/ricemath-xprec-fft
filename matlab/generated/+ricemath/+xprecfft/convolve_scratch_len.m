function out = convolve_scratch_len(n, m)
    % CONVOLVE_SCRATCH_LEN  Return the scratch length for a convolution of sizes n and m.
    %
    %   out = ricemath.xprecfft.convolve_scratch_len(n, m)
    %
    % Inputs:
    %   n - non-negative integer array (at most 2^53) (count).
    %   m - non-negative integer array (at most 2^53) (count).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - real array with the shape of the inputs.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('convolve_scratch_len', n, m);
end

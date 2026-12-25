function [out, err] = convolve_scratch_len(n, m)
    % CONVOLVE_SCRATCH_LEN  Return the scratch length for a convolution of sizes n and m.
    %
    %   out = ricemath.xprecfft.convolve_scratch_len(n, m)
    %   [out, err] = ricemath.xprecfft.convolve_scratch_len(n, m)
    %
    % Inputs:
    %   n - non-negative integer array (at most 2^53) (count).
    %   m - non-negative integer array (at most 2^53) (count).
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
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'convolve_scratch_len', n, m);
end

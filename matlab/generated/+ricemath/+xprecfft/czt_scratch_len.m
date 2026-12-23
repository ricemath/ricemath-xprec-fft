function out = czt_scratch_len(n, count)
    % CZT_SCRATCH_LEN  Return the scratch length for a chirp z-transform.
    %
    %   out = ricemath.xprecfft.czt_scratch_len(n, count)
    %
    % Inputs:
    %   n - non-negative integer array (at most 2^53) (count).
    %   count - non-negative integer array (at most 2^53) (count).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - real array with the shape of the inputs.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('czt_scratch_len', n, count);
end

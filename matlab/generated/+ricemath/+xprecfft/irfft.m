function out = irfft(x, n)
    % IRFFT  Call the C function rm_xprecfft_irfft.
    %
    %   out = ricemath.xprecfft.irfft(x, n)
    %
    % Inputs:
    %   x - complex vector, or struct with fields re, im, each a real vector or a hi/lo struct (unitless).
    %   n - non-negative integer, the length of the result (count).
    % Outputs:
    %   out - struct with column vectors hi, lo.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('irfft', x, n);
end

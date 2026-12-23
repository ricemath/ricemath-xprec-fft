function out = convolve(a, b)
    % CONVOLVE  Call the C function rm_xprecfft_convolve.
    %
    %   out = ricemath.xprecfft.convolve(a, b)
    %
    % Inputs:
    %   a - real vector, or struct with fields hi, lo (vectors) (unitless).
    %   b - real vector, or struct with fields hi, lo (vectors) (unitless).
    % Outputs:
    %   out - struct with column vectors hi, lo.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('convolve', a, b);
end

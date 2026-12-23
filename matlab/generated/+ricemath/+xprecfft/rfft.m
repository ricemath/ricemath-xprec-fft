function out = rfft(x)
    % RFFT  Call the C function rm_xprecfft_rfft.
    %
    %   out = ricemath.xprecfft.rfft(x)
    %
    % Inputs:
    %   x - real vector, or struct with fields hi, lo (vectors) (unitless).
    % Outputs:
    %   out - struct with fields re, im, each a struct of column vectors hi, lo.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('rfft', x);
end

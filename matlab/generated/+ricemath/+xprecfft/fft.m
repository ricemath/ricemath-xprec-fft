function out = fft(x, direction)
    % FFT  Call the C function rm_xprecfft_fft.
    %
    %   out = ricemath.xprecfft.fft(x, direction)
    %
    % Inputs:
    %   x - complex vector, or struct with fields re, im, each a real vector or a hi/lo struct (unitless).
    %   direction - integer, -1 or +1 (unitless).
    % Outputs:
    %   out - struct with fields re, im, each a struct of column vectors hi, lo.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('fft', x, direction);
end

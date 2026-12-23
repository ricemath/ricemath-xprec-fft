function [out, variance] = fft_u(x, direction, std_dev)
    % FFT_U  Call the C function rm_xprecfft_fft_u.
    %
    %   [out, variance] = ricemath.xprecfft.fft_u(x, direction, std_dev)
    %
    % Inputs:
    %   x - complex vector, or struct with fields re, im, each a real vector or a hi/lo struct (unitless).
    %   direction - integer, -1 or +1 (unitless).
    %   std_dev - complex vector, or struct with fields re, im (real vectors) (unitless).
    % Outputs:
    %   out - struct with fields re, im, each a struct of column vectors hi, lo.
    %   variance - struct with column vectors re, im, cov (squared sample units).
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, variance] = ricemath_xprecfft_call('fft_u', x, direction, std_dev);
end

function [out, factor] = deconvolve(y, h)
    % DECONVOLVE  Call the C function rm_xprecfft_deconvolve.
    %
    %   [out, factor] = ricemath.xprecfft.deconvolve(y, h)
    %
    % Inputs:
    %   y - real vector, or struct with fields hi, lo (vectors) (unitless).
    %   h - real vector, or struct with fields hi, lo (vectors) (unitless).
    % Outputs:
    %   out - struct with column vectors hi, lo.
    %   factor - column vector.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, factor] = ricemath_xprecfft_call('deconvolve', y, h);
end

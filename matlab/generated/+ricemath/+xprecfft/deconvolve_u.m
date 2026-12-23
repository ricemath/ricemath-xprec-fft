function [out, variance, factor] = deconvolve_u(y, h, std_dev)
    % DECONVOLVE_U  Call the C function rm_xprecfft_deconvolve_u.
    %
    %   [out, variance, factor] = ricemath.xprecfft.deconvolve_u(y, h, std_dev)
    %
    % Inputs:
    %   y - real vector, or struct with fields hi, lo (vectors) (unitless).
    %   h - real vector, or struct with fields hi, lo (vectors) (unitless).
    %   std_dev - real vector (unitless).
    % Outputs:
    %   out - struct with column vectors hi, lo.
    %   variance - column vector.
    %   factor - column vector.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, variance, factor] = ricemath_xprecfft_call('deconvolve_u', y, h, std_dev);
end

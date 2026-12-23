function [out, variance] = rfft_u(x, std_dev)
    % RFFT_U  Call the C function rm_xprecfft_rfft_u.
    %
    %   [out, variance] = ricemath.xprecfft.rfft_u(x, std_dev)
    %
    % Inputs:
    %   x - real vector, or struct with fields hi, lo (vectors) (unitless).
    %   std_dev - complex vector, or struct with fields re, im (real vectors) (unitless).
    % Outputs:
    %   out - struct with fields re, im, each a struct of column vectors hi, lo.
    %   variance - struct with column vectors re, im, cov (squared sample units).
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, variance] = ricemath_xprecfft_call('rfft_u', x, std_dev);
end

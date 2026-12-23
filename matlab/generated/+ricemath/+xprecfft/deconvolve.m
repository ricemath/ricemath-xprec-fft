function [out, factor, err] = deconvolve(y, h)
    % DECONVOLVE  Call the C function rm_xprecfft_deconvolve.
    %
    %   [out, factor] = ricemath.xprecfft.deconvolve(y, h)
    %   [out, factor, err] = ricemath.xprecfft.deconvolve(y, h)
    %
    % Inputs:
    %   y - real vector, or struct with fields hi, lo (vectors) (unitless).
    %   h - real vector, or struct with fields hi, lo (vectors) (unitless).
    % Outputs:
    %   out - struct with column vectors hi, lo.
    %   factor - column vector.
    %   err - only in the form with one more output: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, factor, err] = ricemath_xprecfft_call([nargout, 2], 'deconvolve', y, h);
end

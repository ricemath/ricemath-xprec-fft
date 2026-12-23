function [out, err] = convolve(a, b)
    % CONVOLVE  Call the C function rm_xprecfft_convolve.
    %
    %   out = ricemath.xprecfft.convolve(a, b)
    %   [out, err] = ricemath.xprecfft.convolve(a, b)
    %
    % Inputs:
    %   a - real vector, or struct with fields hi, lo (vectors) (unitless).
    %   b - real vector, or struct with fields hi, lo (vectors) (unitless).
    % Outputs:
    %   out - struct with column vectors hi, lo.
    %   err - only in the form with one more output: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'convolve', a, b);
end

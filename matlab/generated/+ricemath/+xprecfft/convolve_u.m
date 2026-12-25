function [out, variance, err] = convolve_u(a, b, std_dev_a, std_dev_b)
    % CONVOLVE_U  Call the C function rm_xprecfft_convolve_u.
    %
    %   [out, variance] = ricemath.xprecfft.convolve_u(a, b, std_dev_a, std_dev_b)
    %   [out, variance, err] = ricemath.xprecfft.convolve_u(a, b, std_dev_a, std_dev_b)
    %
    % Inputs:
    %   a - real vector, or struct with fields hi, lo (vectors) (unitless).
    %   b - real vector, or struct with fields hi, lo (vectors) (unitless).
    %   std_dev_a - real vector (unitless).
    %   std_dev_b - real vector (unitless).
    % Outputs:
    %   out - struct with column vectors hi, lo.
    %   variance - column vector.
    %   err - only in the form with one more output: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, variance, err] = ricemath_xprecfft_call([nargout, 2], 'convolve_u', a, b, std_dev_a, std_dev_b);
end

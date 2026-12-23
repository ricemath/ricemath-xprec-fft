function [out, err] = unit(k, n)
    % UNIT  Return the root of unity exp(2*pi*i*k/n) as a double-double complex.
    %
    %   out = ricemath.xprecfft.unit(k, n)
    %   [out, err] = ricemath.xprecfft.unit(k, n)
    %
    % Inputs:
    %   k - non-negative integer array (at most 2^53) (index).
    %   n - non-negative integer array (at most 2^53) (count).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - struct with fields re, im; each field has the input shape.
    %   err - only in the form with two outputs: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'unit', k, n);
end

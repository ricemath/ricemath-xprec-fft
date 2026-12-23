function [out, err] = sub(a, b)
    % SUB  Subtract two double-double numbers.
    %
    %   out = ricemath.xprecfft.sub(a, b)
    %   [out, err] = ricemath.xprecfft.sub(a, b)
    %
    % Inputs:
    %   a - struct with fields hi, lo (unitless).
    %   b - struct with fields hi, lo (unitless).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - struct with fields hi, lo; each field has the input shape.
    %   err - only in the form with two outputs: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'sub', a, b);
end

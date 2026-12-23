function [out, err] = sqrt(value)
    % SQRT  Return the square root of a double-double number.
    %
    %   out = ricemath.xprecfft.sqrt(value)
    %   [out, err] = ricemath.xprecfft.sqrt(value)
    %
    % Inputs:
    %   value - struct with fields hi, lo (unitless).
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
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'sqrt', value);
end

function out = sqrt(value)
    % SQRT  Return the square root of a double-double number.
    %
    %   out = ricemath.xprecfft.sqrt(value)
    %
    % Inputs:
    %   value - struct with fields hi, lo (unitless).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - struct with fields hi, lo; each field has the input shape.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('sqrt', value);
end

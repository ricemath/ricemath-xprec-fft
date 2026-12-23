function out = div(a, b)
    % DIV  Divide two double-double numbers.
    %
    %   out = ricemath.xprecfft.div(a, b)
    %
    % Inputs:
    %   a - struct with fields hi, lo (unitless).
    %   b - struct with fields hi, lo (unitless).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - struct with fields hi, lo; each field has the input shape.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('div', a, b);
end

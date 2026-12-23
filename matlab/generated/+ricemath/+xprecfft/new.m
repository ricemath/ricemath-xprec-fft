function out = new(hi, lo)
    % NEW  Build a double-double number from a high and a low part.
    %
    %   out = ricemath.xprecfft.new(hi, lo)
    %
    % Inputs:
    %   hi - real array (unitless).
    %   lo - real array (unitless).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - struct with fields hi, lo; each field has the input shape.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_xprecfft_call('new', hi, lo);
end

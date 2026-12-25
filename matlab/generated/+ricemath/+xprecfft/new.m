function [out, err] = new(hi, lo)
    % NEW  Build a double-double number from a high and a low part.
    %
    %   out = ricemath.xprecfft.new(hi, lo)
    %   [out, err] = ricemath.xprecfft.new(hi, lo)
    %
    % Inputs:
    %   hi - real array (unitless).
    %   lo - real array (unitless).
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
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'new', hi, lo);
end

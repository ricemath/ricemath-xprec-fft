function [out, err] = hi(value)
    % HI  Return the high part of a double-double number.
    %
    %   out = ricemath.xprecfft.hi(value)
    %   [out, err] = ricemath.xprecfft.hi(value)
    %
    % Inputs:
    %   value - struct with fields hi, lo (unitless).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - real array with the shape of the inputs.
    %   err - only in the form with two outputs: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'hi', value);
end

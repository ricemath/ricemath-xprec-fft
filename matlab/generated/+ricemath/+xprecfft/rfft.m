function [out, err] = rfft(x)
    % RFFT  Call the C function rm_xprecfft_rfft.
    %
    %   out = ricemath.xprecfft.rfft(x)
    %   [out, err] = ricemath.xprecfft.rfft(x)
    %
    % Inputs:
    %   x - real vector, or struct with fields hi, lo (vectors) (unitless).
    % Outputs:
    %   out - struct with fields re, im, each a struct of column vectors hi, lo.
    %   err - only in the form with one more output: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'rfft', x);
end

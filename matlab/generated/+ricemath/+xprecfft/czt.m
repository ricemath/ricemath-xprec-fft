function [out, err] = czt(x, start, step, count)
    % CZT  Call the C function rm_xprecfft_czt.
    %
    %   out = ricemath.xprecfft.czt(x, start, step, count)
    %   [out, err] = ricemath.xprecfft.czt(x, start, step, count)
    %
    % Inputs:
    %   x - complex vector, or struct with fields re, im, each a real vector or a hi/lo struct (unitless).
    %   start - real scalar (cycles per sample).
    %   step - real scalar (cycles per sample).
    %   count - non-negative integer, the length of the result (count).
    % Outputs:
    %   out - struct with fields re, im, each a struct of column vectors hi, lo.
    %   err - only in the form with one more output: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'czt', x, start, step, count);
end

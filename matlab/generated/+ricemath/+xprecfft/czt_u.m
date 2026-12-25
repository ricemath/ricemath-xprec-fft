function [out, variance, err] = czt_u(x, start, step, std_dev, count)
    % CZT_U  Call the C function rm_xprecfft_czt_u.
    %
    %   [out, variance] = ricemath.xprecfft.czt_u(x, start, step, std_dev, count)
    %   [out, variance, err] = ricemath.xprecfft.czt_u(x, start, step, std_dev, count)
    %
    % Inputs:
    %   x - complex vector, or struct with fields re, im, each a real vector or a hi/lo struct (unitless).
    %   start - real scalar (cycles per sample).
    %   step - real scalar (cycles per sample).
    %   std_dev - complex vector, or struct with fields re, im (real vectors) (unitless).
    %   count - non-negative integer, the length of the result (count).
    % Outputs:
    %   out - struct with fields re, im, each a struct of column vectors hi, lo.
    %   variance - struct with column vectors re, im, cov (squared sample units).
    %   err - only in the form with one more output: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, variance, err] = ricemath_xprecfft_call([nargout, 2], 'czt_u', x, start, step, std_dev, count);
end

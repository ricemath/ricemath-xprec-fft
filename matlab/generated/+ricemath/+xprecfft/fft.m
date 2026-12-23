function [out, err] = fft(x, direction)
    % FFT  Call the C function rm_xprecfft_fft.
    %
    %   out = ricemath.xprecfft.fft(x, direction)
    %   [out, err] = ricemath.xprecfft.fft(x, direction)
    %
    % Inputs:
    %   x - complex vector, or struct with fields re, im, each a real vector or a hi/lo struct (unitless).
    %   direction - integer, -1 or +1 (unitless).
    % Outputs:
    %   out - struct with fields re, im, each a struct of column vectors hi, lo.
    %   err - only in the form with one more output: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'fft', x, direction);
end

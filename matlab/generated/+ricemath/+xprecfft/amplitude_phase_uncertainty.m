function [out, err] = amplitude_phase_uncertainty(value, variance)
    % AMPLITUDE_PHASE_UNCERTAINTY  Return the amplitude and phase uncertainty of a complex value.
    %
    %   out = ricemath.xprecfft.amplitude_phase_uncertainty(value, variance)
    %   [out, err] = ricemath.xprecfft.amplitude_phase_uncertainty(value, variance)
    %
    % Inputs:
    %   value - struct with fields re, im (unitless).
    %   variance - struct with fields re, im, cov (unitless).
    %     Scalars broadcast; the shape of the result is the shape of the arrays.
    % Outputs:
    %   out - struct with fields amplitude, phase; each field has the input shape.
    %   err - only in the form with two outputs: [] on success, else a struct
    %     with status, kind_name, message and the set detail fields.
    % Errors:
    %   ricemath:xprecfft:<kind> with the detail text of the C library, where kind is
    %   invalid_input, length, overflow, null_pointer or internal.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_xprecfft_call([nargout, 1], 'amplitude_phase_uncertainty', value, variance);
end

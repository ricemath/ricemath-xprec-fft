function varargout = ricemath_xprecfft_call(name, varargin)
    % RICEMATH_XPRECFFT_CALL  Call the MEX gateway of ricemath.xprecfft.
    %
    %   [out1, out2] = ricemath_xprecfft_call(name, arg1, ...)
    %
    % Inputs:
    %   name - function name, or the command version or functions (text).
    %   arg  - real arrays or structs of real arrays; each is converted to double.
    % Outputs:
    %   varargout - the answers of the C library; no arithmetic is done here.
    % Errors:
    %   ricemath:xprecfft:invalid_input for an argument that is not numeric.
    %
    % Copyright (c) 2026 Kevin J. Rice
    args = cellfun(@to_double, varargin, 'UniformOutput', false);
    [varargout{1:max(nargout, 1)}] = ricemath_xprecfft_mex(name, args{:});
end

function value = to_double(value)
    if isstruct(value)
        names = fieldnames(value);
        for k = 1:numel(names)
            value.(names{k}) = to_double(value.(names{k}));
        end
    elseif isnumeric(value) || islogical(value)
        value = double(value);
    else
        error('ricemath:xprecfft:invalid_input', 'an argument is not numeric');
    end
end

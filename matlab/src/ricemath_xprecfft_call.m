function result = ricemath_xprecfft_call(name, varargin)
    % RICEMATH_XPRECFFT_CALL  Call the MEX gateway of ricemath.xprecfft.
    %
    %   result = ricemath_xprecfft_call(name, arg1, ...)
    %
    % Inputs:
    %   name - function name, or the command version or functions (text).
    %   arg  - real arrays or structs of real arrays; each is converted to double.
    % Outputs:
    %   result - the answer of the C library; no arithmetic is done here.
    % Errors:
    %   ricemath:xprecfft:invalid_input for an argument that is not numeric.
    %
    % Copyright (c) 2026 Kevin J. Rice
    args = cellfun(@to_double, varargin, 'UniformOutput', false);
    result = ricemath_xprecfft_mex(name, args{:});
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

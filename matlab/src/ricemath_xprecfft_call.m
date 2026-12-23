function varargout = ricemath_xprecfft_call(first, varargin)
    % RICEMATH_XPRECFFT_CALL  Call the MEX gateway of ricemath.xprecfft.
    %
    %   [out1, ..., err] = ricemath_xprecfft_call([nargout, nout], name, arg1, ...)
    %   out = ricemath_xprecfft_call(name, arg1, ...)
    %
    % Inputs:
    %   first - [nargout, nout] of the wrapper (count), or the function name (text).
    %   name  - function name, or the command version or functions (text).
    %   arg   - real arrays or structs of real arrays; each is converted to double.
    % Outputs:
    %   varargout - the answers of the C library, then err. err is [] on success, else a
    %     struct with status, kind_name, message and the set detail fields (name, reason).
    % Errors:
    %   ricemath:xprecfft:invalid_input for an argument that is not numeric.
    %   ricemath:xprecfft:<kind> for a C status, only when the caller asks for no err output.
    %
    % Copyright (c) 2026 Kevin J. Rice
    if ischar(first)
        args = cellfun(@to_double, varargin, 'UniformOutput', false);
        [varargout{1:max(nargout, 1)}] = ricemath_xprecfft_mex(first, args{:});
        return
    end
    wanted = first(1);
    count = first(2);
    name = varargin{1};
    args = cellfun(@to_double, varargin(2:end), 'UniformOutput', false);
    varargout = cell(1, count + 1);
    varargout{count + 1} = [];
    try
        [varargout{1:count}] = ricemath_xprecfft_mex(name, args{:});
    catch caught
        if wanted <= count || ~strncmp(caught.identifier, 'ricemath:xprecfft:', 18)
            rethrow(caught);
        end
        varargout(1:count) = {[]};
        varargout{count + 1} = make_error(caught);
    end
end

function err = make_error(caught)
    kinds = {'invalid_input', 'length', 'overflow', 'null_pointer', 'internal'};
    kind = caught.identifier(19:end);
    err = struct('status', find(strcmp(kinds, kind), 1), 'kind_name', kind, ...
                 'message', caught.message);
    found = regexp(caught.message, '^[^:]*: argument ([^:]*): (.*)$', 'tokens', 'once');
    if ~isempty(found)
        err.name = found{1};
        err.reason = found{2};
    end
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

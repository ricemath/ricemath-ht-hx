function [result, err] = ricemath_hthx_call(name, varargin)
    % RICEMATH_HTHX_CALL Broadcast real numeric arrays and call the MEX gateway.
    % One output: a C status throws ricemath:hthx:<kind name>.
    % Two outputs: a C status never throws; result is [] and err is a struct with
    % status, kind_name, field, reason and message; err is [] on success.
    % Copyright (c) 2026 Kevin J. Rice
    shape = [1, 1];
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            if any(cellfun(@isstruct, varargin))
                [result, err] = ricemath_hthx_uncertain_call(name, [], varargin, nargout);
                return
            end
            error('ricemath:hthx:invalid_input', 'Inputs must be full real numeric arrays');
        end
        dims = size(value);
        count = max(numel(shape), numel(dims));
        shape(end + 1:count) = 1;
        dims(end + 1:count) = 1;
        if any(shape ~= dims & shape ~= 1 & dims ~= 1)
            error('ricemath:hthx:invalid_input', 'Input shapes do not broadcast');
        end
        shape(shape == 1) = dims(shape == 1);
    end
    varargin = expand_inputs(varargin, shape);
    err = [];
    try
        result = ricemath_hthx_mex(name, varargin{:});
    catch fault
        err = status_struct(fault);
        if nargout < 2
            error(fault.identifier, '%s', err.message);
        end
        result = [];
    end
end

function values = expand_inputs(values, shape)
    for index = 1:numel(values)
        value = values{index};
        dims = size(value);
        dims(end + 1:numel(shape)) = 1;
        if ~isa(value, 'single')
            value = double(value);
        end
        values{index} = repmat(value, shape ./ max(dims, 1));
    end
end

function err = status_struct(fault)
    % The gateway reports "<field>: <reason>" under the identifier of the kind.
    prefix = 'ricemath:hthx:';
    kinds = {'invalid_input', 'no_value', 'no_convergence', 'null_pointer', 'panic', ...
             'unknown_error'};
    message = fault.message;
    gateway = 'ricemath_hthx_mex: ';
    if strncmp(message, gateway, numel(gateway))
        message = message(numel(gateway) + 1:end);
    end
    split = strfind(message, ': ');
    kind = strrep(fault.identifier, prefix, '');
    known = strncmp(fault.identifier, prefix, numel(prefix)) && any(strcmp(kind, kinds));
    if ~known || isempty(split) || strncmp(message, 'Unknown function', 16)
        rethrow(fault);
    end
    field = message(1:split(1) - 1);
    if isempty(field)
        field = '';
    end
    reason = message(split(1) + 2:end);
    words = strrep(kind, '_', ' ');
    if strcmp(kind, 'invalid_input') && ~isempty(field)
        words = [words ' ' field];
    end
    err = struct('status', find(strcmp(kind, kinds)), 'kind_name', kind, 'field', field, ...
                 'reason', reason, 'message', [words ': ' reason]);
end

function result = ricemath_hthx_call(name, varargin)
    % RICEMATH_HTHX_CALL Broadcast real numeric arrays and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    shape = [1, 1];
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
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
    for index = 1:numel(varargin)
        value = varargin{index};
        dims = size(value);
        dims(end + 1:numel(shape)) = 1;
        if ~isa(value, 'single')
            value = double(value);
        end
        varargin{index} = repmat(value, shape ./ max(dims, 1));
    end
    result = ricemath_hthx_mex(name, varargin{:});
end

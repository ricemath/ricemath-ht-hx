function [result, err] = ricemath_hthx_uncertain_call(name, correlation, args, nargs_out)
    % RICEMATH_HTHX_UNCERTAIN_CALL Call a function with uncertain scalar-struct inputs.
    % An uncertain number is a scalar struct with the fields value and std_dev.
    % The result struct has value, std_dev, gradient and unavailable.
    % Several outputs give one such struct per output name, plus unavailable.
    % One output: a C status throws ricemath:hthx:<kind name>; two outputs: err holds it.
    % Copyright (c) 2026 Kevin J. Rice
    err = [];
    try
        result = evaluate(name, correlation, args);
    catch fault
        err = fault_struct(fault);
        if nargs_out < 2
            error(fault.identifier, '%s', err.message);
        end
        result = [];
    end
end

function result = evaluate(name, correlation, args)
    info = ricemath_hthx_uncertain_info(name);
    if isempty(info)
        invalid('Uncertain inputs are not supported for %s', name);
    end
    if numel(args) ~= numel(info.kinds)
        invalid('Wrong argument count');
    end
    [plain, values, spreads] = split_args(info, args);
    if ~isempty(correlation) && ...
            ~isequal(size(correlation), [numel(values), numel(values)])
        invalid('correlation: expected a square matrix over the real inputs');
    end
    [v, s, g, n] = ricemath_hthx_mex('propagate', name, plain, values, spreads, correlation);
    result = build_result(info, v, s, g, n);
end

function [plain, values, spreads] = split_args(info, args)
    plain = [];
    values = [];
    spreads = [];
    names = info.reals;
    for index = 1:numel(args)
        arg = args{index};
        if info.kinds(index) ~= 'D'
            check_plain(arg, 'argument');
            plain(end + 1) = double(arg); %#ok<AGROW>
            continue
        end
        label = names{numel(values) + 1};
        [values(end + 1), spreads(end + 1)] = measured(arg, label); %#ok<AGROW>
    end
end

function [value, spread] = measured(arg, label)
    if isstruct(arg)
        if ~isscalar(arg)
            invalid('%s: an array of structs is not supported', label);
        end
        if ~isfield(arg, 'value') || ~isfield(arg, 'std_dev')
            invalid('%s: a struct needs the fields value and std_dev', label);
        end
        check_plain(arg.value, label);
        check_plain(arg.std_dev, [label ' std_dev']);
        value = double(arg.value);
        spread = double(arg.std_dev);
    else
        check_plain(arg, label);
        value = double(arg);
        spread = 0;
    end
end

function check_plain(value, label)
    if ~isnumeric(value) || ~isreal(value) || issparse(value) || ~isscalar(value)
        invalid('%s: expected a real numeric scalar', label);
    end
end

function result = build_result(info, v, s, g, n)
    outputs = info.outputs;
    unavailable = struct();
    for index = 1:numel(outputs)
        [kind, position] = decode(n(index));
        if kind == 1
            warn_near(info.reals, position);
        elseif kind == 2
            unavailable.(outputs{index}) = ricemath_hthx_mex('note_text', n(index));
        end
    end
    if numel(outputs) == 1
        result = struct('value', v(1), 'std_dev', s(1), 'gradient', g(1, :));
    else
        result = struct();
        for index = 1:numel(outputs)
            result.(outputs{index}) = struct('value', v(index), 'std_dev', s(index), ...
                                             'gradient', g(index, :));
        end
    end
    result.unavailable = unavailable;
end

function [kind, position] = decode(note)
    kind = mod(note, 256);
    position = floor(note / 256) - 1;
end

function warn_near(reals, position)
    if position >= 0 && position < numel(reals)
        warning('ricemath:hthx:near_limit', 'near_limit: input %s', reals{position + 1});
    else
        warning('ricemath:hthx:near_limit', 'near_limit: a seam with no named input');
    end
end

function invalid(varargin)
    error('ricemath:hthx:invalid_input', varargin{:});
end

function err = fault_struct(fault)
    message = fault.message;
    gateway = 'ricemath_hthx_mex: ';
    if strncmp(message, gateway, numel(gateway))
        message = message(numel(gateway) + 1:end);
    end
    kind = strrep(fault.identifier, 'ricemath:hthx:', '');
    words = strrep(kind, '_', ' ');
    split = strfind(message, ': ');
    field = '';
    reason = message;
    if ~isempty(split)
        field = message(1:split(1) - 1);
        reason = message(split(1) + 2:end);
    end
    err = struct('status', 1, 'kind_name', kind, 'field', field, 'reason', reason, ...
                 'message', [strtrim([words ' ' field]) ': ' reason]);
end

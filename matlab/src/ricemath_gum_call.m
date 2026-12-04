function [result, err] = ricemath_gum_call(name, vector, varargin)
    % RICEMATH_GUM_CALL Broadcast real arrays and call the scalar MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if ~isempty(varargin) && isequal(varargin{end}, 'single')
        name = [name '_f32'];
        varargin(end) = [];
    end
    if vector
        [result, err] = ricemath_gum_mex(name, varargin{:});
    else
        [result, err] = broadcast_call(name, varargin{:});
    end
    if ~isempty(err)
        prefix = strrep(err.kind_name, '_', ' ');
        if strcmp(err.kind_name, 'invalid_input')
            prefix = [prefix ' ' err.field];
        end
        err.message = [prefix ': ' err.reason];
        if nargout < 2
            error(['ricemath:gum:' err.kind_name], '%s', err.message);
        end
    end
end

function [result, err] = broadcast_call(name, varargin)
    % Expand scalar inputs before invoking the checked gateway.
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isreal(value) || issparse(value) || ...
                ~(isa(value, 'double') || isa(value, 'single') || isa(value, 'uint64'))
            error('ricemath:gum:invalid_input', 'Expected full real numeric arrays');
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = 1:numel(varargin)
        target = size(shape);
        original = size(varargin{index});
        original(end + 1:numel(target)) = 1;
        varargin{index} = repmat(varargin{index}, target ./ max(original, 1));
    end
    [result, err] = ricemath_gum_mex(name, varargin{:});
end

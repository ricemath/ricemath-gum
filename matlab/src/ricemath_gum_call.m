function result = ricemath_gum_call(name, vector, varargin)
    % RICEMATH_GUM_CALL Broadcast real arrays and call the scalar MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if vector
        result = ricemath_gum_mex(name, varargin{:});
        return;
    end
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
    result = ricemath_gum_mex(name, varargin{:});
end

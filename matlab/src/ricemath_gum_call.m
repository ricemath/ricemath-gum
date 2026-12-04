function result = ricemath_gum_call(name, varargin)
    % RICEMATH_GUM_CALL Broadcast real arrays and call the scalar MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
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
        varargin{index} = bsxfun(@(a, b) a, varargin{index}, shape);
    end
    result = ricemath_gum_mex(name, varargin{:});
end

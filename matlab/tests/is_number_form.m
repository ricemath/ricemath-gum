function result = is_number_form(name, header_names, wrapper_names)
    % IS_NUMBER_FORM Check that an omitted form has a C and MATLAB plain function.
    % Copyright (c) 2026 Kevin J. Rice
    plain = regexprep(name, '_(f32|ratio|i64)$', '');
    % The number forms of this language come with their own task.
    result = ~strcmp(plain, name) && any(strcmp(plain, header_names)) && ...
             any(strcmp(plain, wrapper_names));
end

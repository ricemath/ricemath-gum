function result = is_number_form(name, header_names, wrapper_names)
    % IS_NUMBER_FORM Check that an omitted form has a C and MATLAB plain function.
    % Copyright (c) 2026 Kevin J. Rice
    plain = regexprep(name, '_(f32|ratio|i64)$', '');
    % The number forms of this language come with their own task.
    result = ~strcmp(plain, name) && any(strcmp(plain, header_names)) && ...
             any(strcmp(plain, wrapper_names));
end

%!test
%! % Given a plain C and MATLAB function, When forms are checked, Then they may be omitted.
%! for suffix = {'_f32', '_ratio', '_i64'}
%!     name = ['normal_cdf' suffix{1}];
%!     assert(is_number_form(name, {'normal_cdf'}, {'normal_cdf'}));
%!     assert(~is_number_form(name, {}, {'normal_cdf'}));
%!     assert(~is_number_form(name, {'normal_cdf'}, {}));
%! end
%! assert(~is_number_form('normal_cdf_other', {'normal_cdf'}, {'normal_cdf'}));
%! assert(~is_number_form('normal_cdf', {'normal_cdf'}, {'normal_cdf'}));

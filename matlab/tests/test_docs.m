function test_docs(document)
    % TEST_DOCS Keep the documented script and every output line checked.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    block = regexp(document, '```matlab\n(.*?)```', 'tokens', 'once');
    assert(~isempty(block), 'Missing MATLAB example block');
    assert(strcmp(block{1}, fileread(script)), 'Documented script differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    block = regexp(document, [marker '\s*```text\n(.*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'Missing expected output block');
    actual = evalc(fileread(script));
    expected = strsplit(block{1}, sprintf('\n'), 'collapsedelimiters', false);
    actual = strsplit(actual, sprintf('\n'), 'collapsedelimiters', false);
    assert(numel(actual) == numel(expected), 'Example output line count differs');
    for index = 1:numel(expected)
        assert(strcmp(actual{index}, expected{index}), ...
               'Example output line %d: expected "%s", got "%s"', ...
               index, expected{index}, actual{index});
    end
    [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    names = strsplit(strtrim(listing), sprintf('\n'));
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.hthx.' names{index} '('])), ...
               'Document omits function %s', names{index});
    end
end

%!test
%! % Given the document, when the example runs, then script and output match.
%! test_docs();

%!test
%! % Given one changed output line, when checked, then the failure names that line.
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! tail = document(start:end);
%! tail = strrep(tail, 'counterflow effectiveness:', 'changed effectiveness:');
%! document = [document(1:start - 1) tail];
%! caught = false;
%! try
%!   test_docs(document);
%! catch fault
%!   caught = true;
%!   assert(~isempty(strfind(fault.message, 'Example output line 1:')));
%! end
%! assert(caught, 'A changed output line must fail');

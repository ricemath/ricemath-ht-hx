# Excel XLL

This folder implements the native add-in for 64-bit Excel on Windows.
See [installation, function list and examples](../docs/excel-xll.md).

## `version`

`=HX.VERSION()` takes no arguments and returns the linked C library version as
worksheet text. It calls `rm_hx_version`; no status or error detail is needed.
The XLL harness compares the full text with the C result on repeated calls and
checks that Excel registers and unregisters `xll_version`.

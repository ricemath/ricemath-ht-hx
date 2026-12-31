# Tests on Windows, Alpine and emulated systems

- The licence-text tests run the shell-script test only on Unix (`#[cfg(unix)]`); the other tests run on Windows.
- The SONAME test finds the shared library in the target folders, and on musl or a cross build without a library it prints one line and ends. On Linux and macOS a missing library stays an error.
- The release CI builds the C library before the tests that need it, and the musl job runs the SONAME test.

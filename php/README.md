# ricemath-ht-hx for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
The PHP package is `ricemath/ht-hx`. Its namespace is `RiceMath\HtHx`. It calls the RiceMath C library with the FFI extension of PHP.
It needs PHP 8.2 or later with `ext-ffi` and no other package.

## Install

The package is not in a package index yet. Build it from the source in this repository.

1. Build the C library:

```sh
cargo build --release -p ricemath-ht-hx-capi
```

2. Copy the `php/` folder to your project, for example to `vendor-local/ht-hx`.
3. Add a Composer path repository to the `composer.json` of your project:

```json
{
    "repositories": [{ "type": "path", "url": "vendor-local/ht-hx" }],
    "require": { "ricemath/ht-hx": "*" }
}
```

4. Run `composer update ricemath/ht-hx`.

The package looks for the C library in this order:

1. The file that the environment variable `RICEMATH_HT_HX_LIB` names.
2. The folder `lib/` of the package. Copy `libricemath_ht_hx_capi.so` there.
3. The system search of the operating system.

When no place has the library, `HtHxException` names each place that it tried.

### The FFI extension

The setting `ffi.enable` has three values. The default is `preload`. With `preload` the FFI works in the command line program (`php`) and in a preloaded file only. A web server (PHP-FPM or Apache) cannot call `FFI::cdef` in a request with `preload`.
For a web server, use one of these two ways:

- Set `ffi.enable=1` in `php.ini`. Then every script can use the FFI.
- Keep `ffi.enable=preload` and set `opcache.preload` to a PHP file that loads the package. The package then loads the library one time for all requests.

For one command line run, write `php -d ffi.enable=1 program.php`.

## Example

```php
<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\HtHx\Arrangement;
use RiceMath\HtHx\HtHxException;
use RiceMath\HtHx\Hthx;

$effectiveness = Hthx::counterflowEffectiveness(1.0, 1.0);
printf("Effectiveness: %.6f\n", $effectiveness);
$rating = Hthx::rate(Arrangement::Counterflow, 1, 400.0, 300.0, 10.0, 20.0, 15.0);
printf("Duty: %.3f\n", $rating->duty);
printf("Hot outlet: %.3f\n", $rating->tHotOut);
try {
    Hthx::counterflowEffectiveness(-1.0, 1.0);
} catch (HtHxException $error) {
    echo $error->getMessage(), "\n";
}
```

The program prints:

```text
Effectiveness: 0.500000
Duty: 690.785
Hot outlet: 330.921
INVALID_INPUT in input ntu (position 0): must be finite and at least 0
```

Write `400.0` and not `400` for a value with a fraction. With `declare(strict_types=1)` PHP accepts a whole number for a `float` input.

## How to read an error

A call that the library rejects throws `HtHxException`.
`$error->kind` is an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` or `LIBRARY_NOT_FOUND`.
`$error->field` is the name of the input at fault and `$error->inputPosition` is its place, counted from 0, or -1 when no input is named.
`$error->reason` is a short text. `$error->expected`, `$error->found`, `$error->index`, `$error->expectedValue` and `$error->foundValue` give more detail when the library has it, and are null when it has not.
The program goes on after an error. The error text is in the last line of the example above.

## Functions

Each function is a static method of `Hthx`. Method names are the function names in lowerCamelCase.
The method with no suffix uses the 64-bit form. The suffix `F32` marks the 32-bit form.
The suffix `U` marks the uncertain form and `Propagate` marks the form for arrays and correlated inputs.
Arguments are in the order of the Inputs list. Where a function has an arrangement, give the `Arrangement` and then the number of shell passes.
A result with several values is an `array` (`pAndR`, `counterflowTemperaturesAt`, `parallelFlowTemperaturesAt`) or a readonly object (`Rating` and `Peak`).
Use one temperature unit for all temperatures.
`Hthx::version()` gives the version of the native library. `Hthx::noteText()` gives the text of a note number.
Methods keep no memory after they return.

Every function of the C library can be called from PHP, with two exceptions.
`rm_hx_error_kind` and `rm_hx_error_kind_name` are not methods, because the package turns the status of a call into an `ErrorKind` for you.
The file `not-in-this-package.tsv` lists them.
The C library has no function with a callback and no `bulk` or `batch` call. The batch functions are in the Rust library only.

<!-- function-table:begin -->
<!-- function-table:end -->

<!-- function-sections:begin -->
<!-- function-sections:end -->

## Numbers with a standard deviation

Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, what `std_dev` means and what a warning looks like.

A method with the suffix `U` takes a `Measured` (a value and a standard deviation) for each real input, in the plain order. Inputs that are exact (the arrangement, the passes, the number of units) keep their plain types.
A method with one output returns an `UncertainResult`. A method with several outputs returns an `array` of `UncertainResult`.
`UncertainResult` has `value`, `stdDev`, `note` and `noteText`. A `note` of 0 means nothing to report. A `note` of 1 (`near_limit`) means that an input is close to a limit. A `note` of 2 means that the value is not available: `value` and `stdDev` are NAN.
Read `note` after each call: a call that returns without an error can still have a note.

```php
$result = Hthx::counterflowEffectivenessU(new Measured(1.0, 0.01), new Measured(1.0, 0.0));
echo $result->value, " ", $result->stdDev, " ", $result->noteText, "\n";
```

A `U` call throws `HtHxException` for an input that the plain call rejects. A `Propagate` call takes arrays of values and standard deviations, and an optional correlation matrix, and gives a `Propagation` with `values`, `stdDevs`, `notes` and `gradient`.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

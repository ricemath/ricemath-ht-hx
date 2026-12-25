# ricemath_hx, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)

You call the C library `ricemath_ht_hx_capi` from GnuCOBOL with `CALL`. Each function is `rm_hx_<function>`.

## Install

Build the C library from a checkout: `cargo build --release -p ricemath-ht-hx-capi`. Compile a program with
GnuCOBOL and link the static library. `-fstatic-call` is needed because the C names are longer than 31 characters:

```text
cobc -x -free -fstatic-call -I cobol/copy -o rate cobol/example/rate-exchanger.cob \
  target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm
```

## Quick start

`cobol/example/rate-exchanger.cob` rates a counterflow exchanger. A number goes in `BY VALUE`, a result comes back
`BY REFERENCE`, and `RM-HX-STATUS` is 0 when the call succeeded.

```cobol
CALL "rm_hx_counterflow_effectiveness" USING
    BY VALUE WS-NTU WS-CR
    BY REFERENCE WS-EFFECTIVENESS RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

The copybooks `RMHXCONST` (status and arrangement codes) and `RMHXTYPES` (result and detail areas) are in
`cobol/copy/`. On an error, `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

## Numbers with an uncertainty (optional)

Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, what `std_dev` means and what a warning looks like.

You do not need this section to use the library. Add it when an input has a standard deviation.

Copy `RMHXUDATA` into WORKING-STORAGE and `RMHXUCALL` into the PROCEDURE DIVISION after `STOP RUN`. Each
function has a second form, the paragraph `RM-HX-<FUNCTION>-U`. Set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for
each input in the order of the plain call, then `PERFORM` the paragraph. A standard deviation of 0 is exact. A
correlation matrix is optional: set `RM-HX-U-USE-CORR` to 1 and fill the row-major `RM-HX-U-CORR`; the default is
independent inputs. Arrangement, shell passes and unit count go in `RM-HX-U-ARRANGEMENT`, `RM-HX-U-SHELL-PASSES` and
`RM-HX-U-COUNT`.

Side by side (`cobol/example/uncertain-exchanger.cob`):

```cobol
*> plain
CALL "rm_hx_counterflow_effectiveness" USING
    BY VALUE WS-NTU WS-CR
    BY REFERENCE WS-EFFECTIVENESS RM-HX-ERROR-DETAIL RETURNING RM-HX-STATUS
END-CALL
*> uncertain
MOVE 1.5 TO RM-HX-U-VALUE(1)   MOVE 0.05 TO RM-HX-U-STD-DEV(1)
MOVE 0.5 TO RM-HX-U-VALUE(2)   MOVE 0.02 TO RM-HX-U-STD-DEV(2)
PERFORM RM-HX-COUNTERFLOW-EFFECTIVENESS-U
*> RM-HX-U-OUT-VALUE(1) has the bits of WS-EFFECTIVENESS.
*> RM-HX-U-OUT-STD-DEV(1) and RM-HX-U-OUT-GRAD(1:2) are the new numbers.
```

How to read the note: `RM-HX-U-OUT-NOTE(i)` is 0 when there is nothing to report. Otherwise move it to
`RM-HX-U-NOTE-CODE` and `PERFORM RM-HX-NOTE-TEXT-U`; the text is in `RM-HX-U-NOTE-TEXT`, the input position in
`RM-HX-U-NOTE-INPUT` and its name in `RM-HX-U-NOTE-NAME`. A text that starts with `near_limit` means the status is 0 and
the result is complete; it names the input whose nominal value plus or minus 2 standard deviations leaves its range,
or says that a seam lies within 2 standard deviations (the standard deviation is then the larger side plus the step). A
text that starts with `unavailable` means that output has no value (it is NaN) and the other outputs are normal. A
nominal value outside the range is an error as in the plain call. A negative, infinite or NaN standard deviation gives
an error with `RM-HX-ERR-FIELD` equal to `std_dev`. Check the note after each call: a status of 0 does not mean that
there is no warning.

Plain calls do not change.

## Release notes

See `CHANGELOG.md`.

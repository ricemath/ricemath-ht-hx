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

## Functions

Every function has the name below. Order is the order of `docs/pages/functions.md`.

### `counterflow_effectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**Call:** the C function is `rm_hx_counterflow_effectiveness`. The paragraph for an uncertain call is `RM-HX-COUNTERFLOW-EFFECTIVENESS-U`.

```c
int32_t rm_hx_counterflow_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_counterflow_effectiveness" USING
    BY VALUE WS-NTU WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_counterflow_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `parallel_flow_effectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**Call:** the C function is `rm_hx_parallel_flow_effectiveness`. The paragraph for an uncertain call is `RM-HX-PARALLEL-FLOW-EFFECTIVENESS-U`.

```c
int32_t rm_hx_parallel_flow_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_parallel_flow_effectiveness" USING
    BY VALUE WS-NTU WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_parallel_flow_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `phase_change_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**Call:** the C function is `rm_hx_phase_change_effectiveness`. The paragraph for an uncertain call is `RM-HX-PHASE-CHANGE-EFFECTIVENESS-U`.

```c
int32_t rm_hx_phase_change_effectiveness(double ntu, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_phase_change_effectiveness" USING
    BY VALUE WS-NTU
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_phase_change_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_tube_effectiveness`

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**Call:** the C function is `rm_hx_shell_tube_effectiveness`. The paragraph for an uncertain call is `RM-HX-SHELL-TUBE-EFFECTIVENESS-U`.

```c
int32_t rm_hx_shell_tube_effectiveness(double ntu, double cr, uint32_t shell_passes, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_tube_effectiveness" USING
    BY VALUE WS-NTU WS-CR WS-SHELL-PASSES
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_tube_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_unmixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**Call:** the C function is `rm_hx_crossflow_unmixed_effectiveness`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-UNMIXED-EFFECTIVENESS-U`.

```c
int32_t rm_hx_crossflow_unmixed_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_unmixed_effectiveness" USING
    BY VALUE WS-NTU WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_unmixed_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite in [0, 1000000].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_unmixed_effectiveness_approx`

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**Call:** the C function is `rm_hx_crossflow_unmixed_effectiveness_approx`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-UNMIXED-EFFECTIVENESS-APPROX-U`.

```c
int32_t rm_hx_crossflow_unmixed_effectiveness_approx(double ntu, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_unmixed_effectiveness_approx" USING
    BY VALUE WS-NTU WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_unmixed_effectiveness_approx_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_cmax_mixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Call:** the C function is `rm_hx_crossflow_cmax_mixed_effectiveness`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-CMAX-MIXED-EFFECTIVENESS-U`.

```c
int32_t rm_hx_crossflow_cmax_mixed_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_cmax_mixed_effectiveness" USING
    BY VALUE WS-NTU WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_cmax_mixed_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_cmin_mixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Call:** the C function is `rm_hx_crossflow_cmin_mixed_effectiveness`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-CMIN-MIXED-EFFECTIVENESS-U`.

```c
int32_t rm_hx_crossflow_cmin_mixed_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_cmin_mixed_effectiveness" USING
    BY VALUE WS-NTU WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_cmin_mixed_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_both_mixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**Call:** the C function is `rm_hx_crossflow_both_mixed_effectiveness`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-BOTH-MIXED-EFFECTIVENESS-U`.

```c
int32_t rm_hx_crossflow_both_mixed_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_both_mixed_effectiveness" USING
    BY VALUE WS-NTU WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_both_mixed_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `counterflow_ntu`

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**Call:** the C function is `rm_hx_counterflow_ntu`. The paragraph for an uncertain call is `RM-HX-COUNTERFLOW-NTU-U`.

```c
int32_t rm_hx_counterflow_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_counterflow_ntu" USING
    BY VALUE WS-EFFECTIVENESS WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_counterflow_ntu_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `parallel_flow_ntu`

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**Call:** the C function is `rm_hx_parallel_flow_ntu`. The paragraph for an uncertain call is `RM-HX-PARALLEL-FLOW-NTU-U`.

```c
int32_t rm_hx_parallel_flow_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_parallel_flow_ntu" USING
    BY VALUE WS-EFFECTIVENESS WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_parallel_flow_ntu_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `phase_change_ntu`

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**Call:** the C function is `rm_hx_phase_change_ntu`. The paragraph for an uncertain call is `RM-HX-PHASE-CHANGE-NTU-U`.

```c
int32_t rm_hx_phase_change_ntu(double effectiveness, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_phase_change_ntu" USING
    BY VALUE WS-EFFECTIVENESS
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_phase_change_ntu_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_tube_ntu`

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**Call:** the C function is `rm_hx_shell_tube_ntu`. The paragraph for an uncertain call is `RM-HX-SHELL-TUBE-NTU-U`.

```c
int32_t rm_hx_shell_tube_ntu(double effectiveness, double cr, uint32_t shell_passes, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_tube_ntu" USING
    BY VALUE WS-EFFECTIVENESS WS-CR WS-SHELL-PASSES
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_tube_ntu_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_unmixed_ntu`

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**Call:** the C function is `rm_hx_crossflow_unmixed_ntu`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-UNMIXED-NTU-U`.

```c
int32_t rm_hx_crossflow_unmixed_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_unmixed_ntu" USING
    BY VALUE WS-EFFECTIVENESS WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_unmixed_ntu_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_cmax_mixed_ntu`

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Call:** the C function is `rm_hx_crossflow_cmax_mixed_ntu`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-CMAX-MIXED-NTU-U`.

```c
int32_t rm_hx_crossflow_cmax_mixed_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_cmax_mixed_ntu" USING
    BY VALUE WS-EFFECTIVENESS WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_cmax_mixed_ntu_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_cmin_mixed_ntu`

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Call:** the C function is `rm_hx_crossflow_cmin_mixed_ntu`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-CMIN-MIXED-NTU-U`.

```c
int32_t rm_hx_crossflow_cmin_mixed_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_cmin_mixed_ntu" USING
    BY VALUE WS-EFFECTIVENESS WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_cmin_mixed_ntu_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_both_mixed_ntu`

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**Call:** the C function is `rm_hx_crossflow_both_mixed_ntu`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-BOTH-MIXED-NTU-U`.

```c
int32_t rm_hx_crossflow_both_mixed_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_both_mixed_ntu" USING
    BY VALUE WS-EFFECTIVENESS WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_both_mixed_ntu_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `crossflow_both_mixed_peak`

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**Call:** the C function is `rm_hx_crossflow_both_mixed_peak`. The paragraph for an uncertain call is `RM-HX-CROSSFLOW-BOTH-MIXED-PEAK-U`.

```c
int32_t rm_hx_crossflow_both_mixed_peak(double cr, rm_hx_peak *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_crossflow_both_mixed_peak" USING
    BY VALUE WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_crossflow_both_mixed_peak_f32` takes `float` (`COMP-1`).

**Inputs:**

- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `series_counterflow_effectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**Call:** the C function is `rm_hx_series_counterflow_effectiveness`. The paragraph for an uncertain call is `RM-HX-SERIES-COUNTERFLOW-EFFECTIVENESS-U`.

```c
int32_t rm_hx_series_counterflow_effectiveness(double unit_effectiveness, double cr, uint32_t units, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_series_counterflow_effectiveness" USING
    BY VALUE WS-UNIT-EFFECTIVENESS WS-CR WS-UNITS
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_series_counterflow_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `series_counterflow_unit_effectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**Call:** the C function is `rm_hx_series_counterflow_unit_effectiveness`. The paragraph for an uncertain call is `RM-HX-SERIES-COUNTERFLOW-UNIT-EFFECTIVENESS-U`.

```c
int32_t rm_hx_series_counterflow_unit_effectiveness(double effectiveness, double cr, uint32_t units, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_series_counterflow_unit_effectiveness" USING
    BY VALUE WS-EFFECTIVENESS WS-CR WS-UNITS
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_series_counterflow_unit_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `series_parallel_effectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**Call:** the C function is `rm_hx_series_parallel_effectiveness`. The paragraph for an uncertain call is `RM-HX-SERIES-PARALLEL-EFFECTIVENESS-U`.

```c
int32_t rm_hx_series_parallel_effectiveness(double unit_effectiveness, double cr, uint32_t units, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_series_parallel_effectiveness" USING
    BY VALUE WS-UNIT-EFFECTIVENESS WS-CR WS-UNITS
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_series_parallel_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `series_parallel_unit_effectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**Call:** the C function is `rm_hx_series_parallel_unit_effectiveness`. The paragraph for an uncertain call is `RM-HX-SERIES-PARALLEL-UNIT-EFFECTIVENESS-U`.

```c
int32_t rm_hx_series_parallel_unit_effectiveness(double effectiveness, double cr, uint32_t units, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_series_parallel_unit_effectiveness" USING
    BY VALUE WS-EFFECTIVENESS WS-CR WS-UNITS
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_series_parallel_unit_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `counterflow_temperatures_at`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

**Call:** the C function is `rm_hx_counterflow_temperatures_at`. The paragraph for an uncertain call is `RM-HX-COUNTERFLOW-TEMPERATURES-AT-U`.

```c
int32_t rm_hx_counterflow_temperatures_at(double t_hot_in, double t_cold_in, double c_hot, double c_cold, double ua, double z, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_counterflow_temperatures_at" USING
    BY VALUE WS-T-HOT-IN WS-T-COLD-IN WS-C-HOT WS-C-COLD WS-UA WS-Z
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_counterflow_temperatures_at_f32` takes `float` (`COMP-1`).

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `parallel_flow_temperatures_at`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

**Call:** the C function is `rm_hx_parallel_flow_temperatures_at`. The paragraph for an uncertain call is `RM-HX-PARALLEL-FLOW-TEMPERATURES-AT-U`.

```c
int32_t rm_hx_parallel_flow_temperatures_at(double t_hot_in, double t_cold_in, double c_hot, double c_cold, double ua, double z, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_parallel_flow_temperatures_at" USING
    BY VALUE WS-T-HOT-IN WS-T-COLD-IN WS-C-HOT WS-C-COLD WS-UA WS-Z
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_parallel_flow_temperatures_at_f32` takes `float` (`COMP-1`).

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `log_mean_temperature_difference`

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**Call:** the C function is `rm_hx_log_mean_temperature_difference`. The paragraph for an uncertain call is `RM-HX-LOG-MEAN-TEMPERATURE-DIFFERENCE-U`.

```c
int32_t rm_hx_log_mean_temperature_difference(double dt_a, double dt_b, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_log_mean_temperature_difference" USING
    BY VALUE WS-DT-A WS-DT-B
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_log_mean_temperature_difference_f32` takes `float` (`COMP-1`).

**Inputs:**

- `dt_a`: K or °C difference; first end difference; finite and greater than 0.
- `dt_b`: same difference unit; second end difference; finite and greater than 0.

**Result:** The log mean temperature difference, in the input difference unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `counterflow_lmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**Call:** the C function is `rm_hx_counterflow_lmtd`. The paragraph for an uncertain call is `RM-HX-COUNTERFLOW-LMTD-U`.

```c
int32_t rm_hx_counterflow_lmtd(double t_hot_in, double t_hot_out, double t_cold_in, double t_cold_out, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_counterflow_lmtd" USING
    BY VALUE WS-T-HOT-IN WS-T-HOT-OUT WS-T-COLD-IN WS-T-COLD-OUT
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_counterflow_lmtd_f32` takes `float` (`COMP-1`).

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `parallel_flow_lmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**Call:** the C function is `rm_hx_parallel_flow_lmtd`. The paragraph for an uncertain call is `RM-HX-PARALLEL-FLOW-LMTD-U`.

```c
int32_t rm_hx_parallel_flow_lmtd(double t_hot_in, double t_hot_out, double t_cold_in, double t_cold_out, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_parallel_flow_lmtd" USING
    BY VALUE WS-T-HOT-IN WS-T-HOT-OUT WS-T-COLD-IN WS-T-COLD-OUT
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_parallel_flow_lmtd_f32` takes `float` (`COMP-1`).

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `p_and_r`

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**Call:** the C function is `rm_hx_p_and_r`. The paragraph for an uncertain call is `RM-HX-P-AND-R-U`.

```c
int32_t rm_hx_p_and_r(double t_in, double t_out, double t_other_in, double t_other_out, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_p_and_r" USING
    BY VALUE WS-T-IN WS-T-OUT WS-T-OTHER-IN WS-T-OTHER-OUT
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_p_and_r_f32` takes `float` (`COMP-1`).

**Inputs:**

- `t_in`: °C or K; chosen stream inlet; any finite value.
- `t_out`: same temperature unit; chosen stream outlet; any finite value.
- `t_other_in`: same temperature unit; other stream inlet; any finite value.
- `t_other_out`: same temperature unit; other stream outlet; any finite value.

**Result:** A pair `[p, r]`, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `mean_temperature_difference`

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**Call:** the C function is `rm_hx_mean_temperature_difference`. The paragraph for an uncertain call is `RM-HX-MEAN-TEMPERATURE-DIFFERENCE-U`.

```c
int32_t rm_hx_mean_temperature_difference(int32_t arrangement, uint32_t shell_passes, double t_hot_in, double t_hot_out, double t_cold_in, double t_cold_out, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_mean_temperature_difference" USING
    BY VALUE WS-ARRANGEMENT WS-SHELL-PASSES WS-T-HOT-IN WS-T-HOT-OUT WS-T-COLD-IN WS-T-COLD-OUT
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_mean_temperature_difference_f32` takes `float` (`COMP-1`).

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** The corrected mean temperature difference in K or °C difference. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `ua_from_temperatures`

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**Call:** the C function is `rm_hx_ua_from_temperatures`. The paragraph for an uncertain call is `RM-HX-UA-FROM-TEMPERATURES-U`.

```c
int32_t rm_hx_ua_from_temperatures(int32_t arrangement, uint32_t shell_passes, double t_hot_in, double t_hot_out, double t_cold_in, double t_cold_out, double duty, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_ua_from_temperatures" USING
    BY VALUE WS-ARRANGEMENT WS-SHELL-PASSES WS-T-HOT-IN WS-T-HOT-OUT WS-T-COLD-IN WS-T-COLD-OUT WS-DUTY
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_ua_from_temperatures_f32` takes `float` (`COMP-1`).

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_tube_correction_factor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**Call:** the C function is `rm_hx_shell_tube_correction_factor`. The paragraph for an uncertain call is `RM-HX-SHELL-TUBE-CORRECTION-FACTOR-U`.

```c
int32_t rm_hx_shell_tube_correction_factor(double p, double r, uint32_t shell_passes, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_tube_correction_factor" USING
    BY VALUE WS-P WS-R WS-SHELL-PASSES
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_tube_correction_factor_f32` takes `float` (`COMP-1`).

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Correction factor F, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_tube_max_p`

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**Call:** the C function is `rm_hx_shell_tube_max_p`. The paragraph for an uncertain call is `RM-HX-SHELL-TUBE-MAX-P-U`.

```c
int32_t rm_hx_shell_tube_max_p(double r, uint32_t shell_passes, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_tube_max_p" USING
    BY VALUE WS-R WS-SHELL-PASSES
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_tube_max_p_f32` takes `float` (`COMP-1`).

**Inputs:**

- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** The limiting P, with no unit; use a smaller P when R is positive. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `correction_factor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**Call:** the C function is `rm_hx_correction_factor`. The paragraph for an uncertain call is `RM-HX-CORRECTION-FACTOR-U`.

```c
int32_t rm_hx_correction_factor(int32_t arrangement, uint32_t shell_passes, double p, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_correction_factor" USING
    BY VALUE WS-ARRANGEMENT WS-SHELL-PASSES WS-P WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_correction_factor_f32` takes `float` (`COMP-1`).

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `effectiveness`

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**Call:** the C function is `rm_hx_effectiveness`. The paragraph for an uncertain call is `RM-HX-EFFECTIVENESS-U`.

```c
int32_t rm_hx_effectiveness(int32_t arrangement, uint32_t shell_passes, double ntu, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_effectiveness" USING
    BY VALUE WS-ARRANGEMENT WS-SHELL-PASSES WS-NTU WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_effectiveness_f32` takes `float` (`COMP-1`).

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `rate`

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

**Call:** the C function is `rm_hx_rate`. The paragraph for an uncertain call is `RM-HX-RATE-U`.

```c
int32_t rm_hx_rate(int32_t arrangement, uint32_t shell_passes, double t_hot_in, double t_cold_in, double c_hot, double c_cold, double ua, rm_hx_rating *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_rate" USING
    BY VALUE WS-ARRANGEMENT WS-SHELL-PASSES WS-T-HOT-IN WS-T-COLD-IN WS-C-HOT WS-C-COLD WS-UA
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_rate_f32` takes `float` (`COMP-1`).

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.

**Result:** A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `ntu`

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

**Call:** the C function is `rm_hx_ntu`. The paragraph for an uncertain call is `RM-HX-NTU-U`.

```c
int32_t rm_hx_ntu(int32_t arrangement, uint32_t shell_passes, double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_ntu" USING
    BY VALUE WS-ARRANGEMENT WS-SHELL-PASSES WS-EFFECTIVENESS WS-CR
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_ntu_f32` takes `float` (`COMP-1`).

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `size_ua`

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

**Call:** the C function is `rm_hx_size_ua`. The paragraph for an uncertain call is `RM-HX-SIZE-UA-U`.

```c
int32_t rm_hx_size_ua(int32_t arrangement, uint32_t shell_passes, double t_hot_in, double t_cold_in, double c_hot, double c_cold, double duty, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_size_ua" USING
    BY VALUE WS-ARRANGEMENT WS-SHELL-PASSES WS-T-HOT-IN WS-T-COLD-IN WS-C-HOT WS-C-COLD WS-DUTY
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_size_ua_f32` takes `float` (`COMP-1`).

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_f_p`

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Call:** the C function is `rm_hx_shell_f_p`. The paragraph for an uncertain call is `RM-HX-SHELL-F-P-U`.

```c
int32_t rm_hx_shell_f_p(double ntu1, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_f_p" USING
    BY VALUE WS-NTU1 WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_f_p_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu1`: no unit; UA / Cs, shell-side heat capacity rate; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0 (may exceed 1).

**Result:** P, no unit, in [0, min(1, 1/r)]. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_f_ntu1`

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Call:** the C function is `rm_hx_shell_f_ntu1`. The paragraph for an uncertain call is `RM-HX-SHELL-F-NTU1-U`.

```c
int32_t rm_hx_shell_f_ntu1(double p, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_f_ntu1" USING
    BY VALUE WS-P WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_f_ntu1_f32` takes `float` (`COMP-1`).

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_f_correction_factor`

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Call:** the C function is `rm_hx_shell_f_correction_factor`. The paragraph for an uncertain call is `RM-HX-SHELL-F-CORRECTION-FACTOR-U`.

```c
int32_t rm_hx_shell_f_correction_factor(double p, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_f_correction_factor" USING
    BY VALUE WS-P WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_f_correction_factor_f32` takes `float` (`COMP-1`).

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit; always 1. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_j_p`

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Call:** the C function is `rm_hx_shell_j_p`. The paragraph for an uncertain call is `RM-HX-SHELL-J-P-U`.

```c
int32_t rm_hx_shell_j_p(double ntu1, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_j_p" USING
    BY VALUE WS-NTU1 WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_j_p_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r]. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_j_ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Call:** the C function is `rm_hx_shell_j_ntu1`. The paragraph for an uncertain call is `RM-HX-SHELL-J-NTU1-U`.

```c
int32_t rm_hx_shell_j_ntu1(double p, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_j_ntu1" USING
    BY VALUE WS-P WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_j_ntu1_f32` takes `float` (`COMP-1`).

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_j_correction_factor`

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Call:** the C function is `rm_hx_shell_j_correction_factor`. The paragraph for an uncertain call is `RM-HX-SHELL-J-CORRECTION-FACTOR-U`.

```c
int32_t rm_hx_shell_j_correction_factor(double p, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_j_correction_factor" USING
    BY VALUE WS-P WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_j_correction_factor_f32` takes `float` (`COMP-1`).

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1]. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_j2_p`

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Call:** the C function is `rm_hx_shell_j2_p`. The paragraph for an uncertain call is `RM-HX-SHELL-J2-P-U`.

```c
int32_t rm_hx_shell_j2_p(double ntu1, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_j2_p" USING
    BY VALUE WS-NTU1 WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_j2_p_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, in [0, 50], with ntu1 (1 + r) at most 60.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. P rises with ntu1 to a peak, then falls. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_j2_ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Call:** the C function is `rm_hx_shell_j2_ntu1`. The paragraph for an uncertain call is `RM-HX-SHELL-J2-NTU1-U`.

```c
int32_t rm_hx_shell_j2_ntu1(double p, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_j2_ntu1" USING
    BY VALUE WS-P WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_j2_ntu1_f32` takes `float` (`COMP-1`).

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_j2_correction_factor`

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Call:** the C function is `rm_hx_shell_j2_correction_factor`. The paragraph for an uncertain call is `RM-HX-SHELL-J2-CORRECTION-FACTOR-U`.

```c
int32_t rm_hx_shell_j2_correction_factor(double p, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_j2_correction_factor" USING
    BY VALUE WS-P WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_j2_correction_factor_f32` takes `float` (`COMP-1`).

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1]. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_x_p`

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Call:** the C function is `rm_hx_shell_x_p`. The paragraph for an uncertain call is `RM-HX-SHELL-X-P-U`.

```c
int32_t rm_hx_shell_x_p(double ntu1, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_x_p" USING
    BY VALUE WS-NTU1 WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_x_p_f32` takes `float` (`COMP-1`).

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_x_ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Call:** the C function is `rm_hx_shell_x_ntu1`. The paragraph for an uncertain call is `RM-HX-SHELL-X-NTU1-U`.

```c
int32_t rm_hx_shell_x_ntu1(double p, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_x_ntu1" USING
    BY VALUE WS-P WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_x_ntu1_f32` takes `float` (`COMP-1`).

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `shell_x_correction_factor`

**In plain words:** Gives the correction factor of a TEMA X shell.

**Call:** the C function is `rm_hx_shell_x_correction_factor`. The paragraph for an uncertain call is `RM-HX-SHELL-X-CORRECTION-FACTOR-U`.

```c
int32_t rm_hx_shell_x_correction_factor(double p, double r, double *out, rm_hx_error_detail *detail);
```

```cobol
CALL "rm_hx_shell_x_correction_factor" USING
    BY VALUE WS-P WS-R
    BY REFERENCE WS-OUT RM-HX-ERROR-DETAIL
    RETURNING RM-HX-STATUS
END-CALL
```

A `double` goes `BY VALUE` as `COMP-2`. A `uint32_t` or `int32_t` goes `BY VALUE` as `BINARY-LONG`. The result goes `BY REFERENCE`. The function `rm_hx_shell_x_correction_factor_f32` takes `float` (`COMP-1`).

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1]. The value is in the output area that the call names.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. `RM-HX-STATUS` is not 0. `RM-HX-ERR-FIELD` names the input and `RM-HX-ERR-REASON` gives the reason.

### `phase_change_ntu_u`

**In plain words:** Same as `phase_change_ntu`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-PHASE-CHANGE-NTU-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_ntu`, in the same order.

**Result:** The size needed when one stream stays at a fixed temperature, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `phase_change_ntu_propagate`

**In plain words:** Same as `phase_change_ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_phase_change_ntu_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_phase_change_ntu_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-PHASE-CHANGE-NTU-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `phase_change_ntu_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `shell_tube_max_p_u`

**In plain words:** Same as `shell_tube_max_p`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-SHELL-TUBE-MAX-P-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_max_p`, in the same order.

**Result:** The largest heat share a shell-and-tube device can reach, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `shell_tube_max_p_propagate`

**In plain words:** Same as `shell_tube_max_p_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_shell_tube_max_p_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_shell_tube_max_p_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-SHELL-TUBE-MAX-P-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_max_p_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `shell_tube_correction_factor_u`

**In plain words:** Same as `shell_tube_correction_factor`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-SHELL-TUBE-CORRECTION-FACTOR-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for a shell-and-tube device, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `shell_tube_correction_factor_propagate`

**In plain words:** Same as `shell_tube_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_shell_tube_correction_factor_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_shell_tube_correction_factor_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-SHELL-TUBE-CORRECTION-FACTOR-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_correction_factor_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `log_mean_temperature_difference_u`

**In plain words:** Same as `log_mean_temperature_difference`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-LOG-MEAN-TEMPERATURE-DIFFERENCE-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `log_mean_temperature_difference`, in the same order.

**Result:** The log mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `log_mean_temperature_difference_propagate`

**In plain words:** Same as `log_mean_temperature_difference_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_log_mean_temperature_difference_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_log_mean_temperature_difference_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-LOG-MEAN-TEMPERATURE-DIFFERENCE-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `log_mean_temperature_difference_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `mean_temperature_difference_u`

**In plain words:** Same as `mean_temperature_difference`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-MEAN-TEMPERATURE-DIFFERENCE-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `mean_temperature_difference`, in the same order.

**Result:** The mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `mean_temperature_difference_propagate`

**In plain words:** Same as `mean_temperature_difference_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_mean_temperature_difference_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_mean_temperature_difference_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-MEAN-TEMPERATURE-DIFFERENCE-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `mean_temperature_difference_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `p_and_r_u`

**In plain words:** Same as `p_and_r`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-P-AND-R-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `p_and_r`, in the same order.

**Result:** P and R, each with its std_dev; an output is unavailable, with a reason, where its slope has no single value.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `p_and_r_propagate`

**In plain words:** Same as `p_and_r_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_p_and_r_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_p_and_r_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-P-AND-R-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `p_and_r_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `ua_from_temperatures_u`

**In plain words:** Same as `ua_from_temperatures`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-UA-FROM-TEMPERATURES-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `ua_from_temperatures`, in the same order.

**Result:** The UA value, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `ua_from_temperatures_propagate`

**In plain words:** Same as `ua_from_temperatures_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_ua_from_temperatures_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_ua_from_temperatures_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-UA-FROM-TEMPERATURES-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `ua_from_temperatures_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `crossflow_both_mixed_correction_factor_u`

**In plain words:** Same as `crossflow_both_mixed_correction_factor`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-CROSSFLOW-BOTH-MIXED-CORRECTION-FACTOR-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `crossflow_both_mixed_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for crossflow with both streams mixed, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `crossflow_both_mixed_correction_factor_propagate`

**In plain words:** Same as `crossflow_both_mixed_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_crossflow_both_mixed_correction_factor_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_crossflow_both_mixed_correction_factor_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-CROSSFLOW-BOTH-MIXED-CORRECTION-FACTOR-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `crossflow_both_mixed_correction_factor_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `phase_change_effectiveness_u`

**In plain words:** Same as `phase_change_effectiveness`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-PHASE-CHANGE-EFFECTIVENESS-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of an exchanger with a phase change, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `phase_change_effectiveness_propagate`

**In plain words:** Same as `phase_change_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_phase_change_effectiveness_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_phase_change_effectiveness_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-PHASE-CHANGE-EFFECTIVENESS-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `phase_change_effectiveness_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `effectiveness_u`

**In plain words:** Same as `effectiveness`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-EFFECTIVENESS-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `effectiveness_propagate`

**In plain words:** Same as `effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_effectiveness_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_effectiveness_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-EFFECTIVENESS-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `effectiveness_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `ntu_u`

**In plain words:** Same as `ntu`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-NTU-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `ntu`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The number of transfer units of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `ntu_propagate`

**In plain words:** Same as `ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_ntu_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_ntu_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-NTU-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `ntu_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `rate_u`

**In plain words:** Same as `rate`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-RATE-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `rate`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the duty and the two outlet temperatures), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `rate_propagate`

**In plain words:** Same as `rate_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_rate_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_rate_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-RATE-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `rate_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `size_ua_u`

**In plain words:** Same as `size_ua`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-SIZE-UA-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for each real input of `size_ua`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The UA that gives a duty, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `size_ua_propagate`

**In plain words:** Same as `size_ua_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_size_ua_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_size_ua_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-SIZE-UA-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `size_ua_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `correction_factor_u`

**In plain words:** Same as `correction_factor`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-CORRECTION-FACTOR-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for p and for r, in the same order; the arrangement stays plain.

**Result:** The correction factor with its std_dev and a near_limit warning when p or r is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `correction_factor_propagate`

**In plain words:** Same as `correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_correction_factor_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_correction_factor_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-CORRECTION-FACTOR-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `correction_factor_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

### `crossflow_both_mixed_peak_u`

**In plain words:** Same as `crossflow_both_mixed_peak`, and it also gives the uncertainty of the result.

**Call:** `PERFORM RM-HX-CROSSFLOW-BOTH-MIXED-PEAK-U` after you set `RM-HX-U-VALUE(i)` and `RM-HX-U-STD-DEV(i)` for each input. The result is in `RM-HX-U-OUT-VALUE(1)` and `RM-HX-U-OUT-STD-DEV(1)`; read `RM-HX-U-OUT-NOTE(i)` for a warning.

**Inputs:** One measured number (value, std_dev) for cr.

**Result:** The NTU and the effectiveness at the peak, each with its std_dev; an output with no finite single derivative is unavailable with a reason and the other stays normal.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `crossflow_both_mixed_peak_propagate`

**In plain words:** Same as `crossflow_both_mixed_peak_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Call:** the C function `rm_hx_crossflow_both_mixed_peak_propagate` (header `ricemath_ht_hx_uncertain.h`). Use `CALL "rm_hx_crossflow_both_mixed_peak_propagate"` with the arrays `BY REFERENCE`. Most programs use the paragraph `RM-HX-CROSSFLOW-BOTH-MIXED-PEAK-U` instead.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `crossflow_both_mixed_peak_u` and the full gradient.

**Errors:** A std_dev or the correlation matrix is not valid, or the plain call fails.

Not in this language: `p_and_r_batch`, `from_f64`, `to_f64`, `abs`, `min`, `max`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `is_nan`, `is_finite`.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

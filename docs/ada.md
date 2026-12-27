<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

# Ada library

`ada/` is a native Ada 2022 port of every public function that this page lists. The package `Ricemath_Ht_Hx` and its child units need only the Ada standard library. You can use them with Alire.

## In plain words

The library helps you size and rate heat exchangers. It tells you how much heat a device moves, how warm both streams are when they leave, and how large a device must be for a heat share you want. Each function takes numbers and gives you a value or an error. No function raises an exception for bad input.

## Install

The crate is not in the Alire index yet. Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-ht-hx
```

With Alire, add the crate from the copy to your project. The crate name is the name in `ada/alire.toml`:

```sh
alr with ricemath_ht_hx --use=<path of the copy>/ada
```

Or build the library with GNAT and `gprbuild`:

```sh
cd ricemath-ht-hx
gprbuild -P ada/ricemath_ht_hx.gpr
```

Then add `with "ricemath_ht_hx.gpr";` to your own project file.

## Use

Most units are generic over the float type. First make the result types, then make each unit that you need:

```ada
with Ricemath_Ht_Hx;
with Ricemath_Flow;
with Ricemath_Rating;

procedure Demo is
   package Types  is new Ricemath_Ht_Hx.Real_Types (Long_Float);
   package Flow   is new Ricemath_Flow (Long_Float, Types);
   package Rating is new Ricemath_Rating (Long_Float, Types);
begin
   null;
end Demo;
```

`Float` works in the same way. Each function returns a `Result`: check `Ok` before you read `Value`. Temperatures share one unit. Heat capacity rates and `Ua` are in W/K, so a duty is in W. NTU, effectiveness and `Cr` have no unit.

## Errors

A function gives an `Error` value. `Ricemath_Ht_Hx.Message` makes the text:

| Kind | Text | Meaning |
|---|---|---|
| `Invalid_Input` | `invalid input NAME: REASON` | An input is outside its domain. |
| `No_Value` | `no value: REASON` | Valid inputs have no finite result. |
| `No_Convergence` | `no convergence: REASON` | An iteration did not meet its stop rule. |

## Units and what each function does


## In plain words


## Words to know


## Heat moved for a known size — flow, shell_tube and crossflow modules

### counterflow_effectiveness

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**Ada call:** `Counterflow_Effectiveness` is in the unit that you make from the generic package `Ricemath_Flow`. The examples call it as `Flow.Counterflow_Effectiveness`.

```ada
function Counterflow_Effectiveness (Ntu, Cr : Real) return Types.Result;
```

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Flow.Counterflow_Effectiveness (1.5, 0.5);
```

### parallel_flow_effectiveness

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**Ada call:** `Parallel_Flow_Effectiveness` is in the unit that you make from the generic package `Ricemath_Flow`. The examples call it as `Flow.Parallel_Flow_Effectiveness`.

```ada
function Parallel_Flow_Effectiveness (Ntu, Cr : Real) return Types.Result;
```

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Flow.Parallel_Flow_Effectiveness (1.5, 0.5);
```

### phase_change_effectiveness

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**Ada call:** `Phase_Change_Effectiveness` is in the unit that you make from the generic package `Ricemath_Flow`. The examples call it as `Flow.Phase_Change_Effectiveness`.

```ada
function Phase_Change_Effectiveness (Ntu : Real) return Types.Result;
```

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Flow.Phase_Change_Effectiveness (1.5);
```

### shell_tube_effectiveness

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**Ada call:** `Shell_Tube_Effectiveness` is in the unit that you make from the generic package `Ricemath_Shell_Tube`. The examples call it as `Shell_Tube.Shell_Tube_Effectiveness`.

```ada
function Shell_Tube_Effectiveness (Ntu, Cr : Real; Shell_Passes : Count) return Result;
```

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Tube.Shell_Tube_Effectiveness (1.5, 0.5, 2);
```

### crossflow_unmixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**Ada call:** `Crossflow_Unmixed_Effectiveness` is in the unit that you make from the generic package `Ricemath_Crossflow_Unmixed`. The examples call it as `Crossflow_Unmixed.Crossflow_Unmixed_Effectiveness`.

```ada
function Crossflow_Unmixed_Effectiveness (Ntu, Cr : Real) return Result;
```

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite in [0, 1000000].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Crossflow_Unmixed.Crossflow_Unmixed_Effectiveness (1.5, 0.5);
```

### crossflow_unmixed_effectiveness_approx

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**Ada call:** `Crossflow_Unmixed_Effectiveness_Approx` is in the unit that you make from the generic package `Ricemath_Crossflow_Unmixed`. The examples call it as `Crossflow_Unmixed.Crossflow_Unmixed_Effectiveness_Approx`.

```ada
function Crossflow_Unmixed_Effectiveness_Approx (Ntu, Cr : Real) return Result;
```

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Crossflow_Unmixed.Crossflow_Unmixed_Effectiveness_Approx (1.5, 0.5);
```

### crossflow_cmax_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Ada call:** `Crossflow_Cmax_Mixed_Effectiveness` is in the unit that you make from the generic package `Ricemath_Crossflow_Mixed`. The examples call it as `Crossflow_Mixed.Crossflow_Cmax_Mixed_Effectiveness`.

```ada
function Crossflow_Cmax_Mixed_Effectiveness (Ntu, Cr : Real) return Result;
```

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Crossflow_Mixed.Crossflow_Cmax_Mixed_Effectiveness (1.5, 0.5);
```

### crossflow_cmin_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Ada call:** `Crossflow_Cmin_Mixed_Effectiveness` is in the unit that you make from the generic package `Ricemath_Crossflow_Mixed`. The examples call it as `Crossflow_Mixed.Crossflow_Cmin_Mixed_Effectiveness`.

```ada
function Crossflow_Cmin_Mixed_Effectiveness (Ntu, Cr : Real) return Result;
```

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Crossflow_Mixed.Crossflow_Cmin_Mixed_Effectiveness (1.5, 0.5);
```

### crossflow_both_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**Ada call:** `Crossflow_Both_Mixed_Effectiveness` is in the unit that you make from the generic package `Ricemath_Crossflow_Mixed`. The examples call it as `Crossflow_Mixed.Crossflow_Both_Mixed_Effectiveness`.

```ada
function Crossflow_Both_Mixed_Effectiveness (Ntu, Cr : Real) return Result;
```

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Crossflow_Mixed.Crossflow_Both_Mixed_Effectiveness (1.5, 0.5);
```


## Size for a requested heat share — flow_inverse, shell_tube and crossflow modules

### counterflow_ntu

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**Ada call:** `Counterflow_Ntu` is in the unit that you make from the generic package `Ricemath_Flow_Inverse`. The examples call it as `Flow_Inverse.Counterflow_Ntu`.

```ada
function Counterflow_Ntu (Effectiveness, Cr : Real) return Result;
```

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Flow_Inverse.Counterflow_Ntu (0.5, 0.5);
```

### parallel_flow_ntu

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**Ada call:** `Parallel_Flow_Ntu` is in the unit that you make from the generic package `Ricemath_Flow_Inverse`. The examples call it as `Flow_Inverse.Parallel_Flow_Ntu`.

```ada
function Parallel_Flow_Ntu (Effectiveness, Cr : Real) return Result;
```

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Flow_Inverse.Parallel_Flow_Ntu (0.5, 0.5);
```

### phase_change_ntu

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**Ada call:** `Phase_Change_Ntu` is in the unit that you make from the generic package `Ricemath_Flow_Inverse`. The examples call it as `Flow_Inverse.Phase_Change_Ntu`.

```ada
function Phase_Change_Ntu (Effectiveness : Real) return Result;
```

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Flow_Inverse.Phase_Change_Ntu (0.5);
```

### shell_tube_ntu

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**Ada call:** `Shell_Tube_Ntu` is in the unit that you make from the generic package `Ricemath_Shell_Tube`. The examples call it as `Shell_Tube.Shell_Tube_Ntu`.

```ada
function Shell_Tube_Ntu (Effectiveness, Cr : Real; Shell_Passes : Count) return Result;
```

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Tube.Shell_Tube_Ntu (0.5, 0.5, 2);
```

### crossflow_unmixed_ntu

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**Ada call:** `Crossflow_Unmixed_Ntu` is in the unit that you make from the generic package `Ricemath_Crossflow_Inverse`. The examples call it as `Crossflow_Inverse.Crossflow_Unmixed_Ntu`.

```ada
function Crossflow_Unmixed_Ntu (Effectiveness, Cr : Real) return Result;
```

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Crossflow_Inverse.Crossflow_Unmixed_Ntu (0.5, 0.5);
```

### crossflow_cmax_mixed_ntu

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Ada call:** `Crossflow_Cmax_Mixed_Ntu` is in the unit that you make from the generic package `Ricemath_Crossflow_Mixed`. The examples call it as `Crossflow_Mixed.Crossflow_Cmax_Mixed_Ntu`.

```ada
function Crossflow_Cmax_Mixed_Ntu (Effectiveness, Cr : Real) return Result;
```

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Crossflow_Mixed.Crossflow_Cmax_Mixed_Ntu (0.5, 0.5);
```

### crossflow_cmin_mixed_ntu

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Ada call:** `Crossflow_Cmin_Mixed_Ntu` is in the unit that you make from the generic package `Ricemath_Crossflow_Mixed`. The examples call it as `Crossflow_Mixed.Crossflow_Cmin_Mixed_Ntu`.

```ada
function Crossflow_Cmin_Mixed_Ntu (Effectiveness, Cr : Real) return Result;
```

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Crossflow_Mixed.Crossflow_Cmin_Mixed_Ntu (0.5, 0.5);
```

### crossflow_both_mixed_ntu

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**Ada call:** `Crossflow_Both_Mixed_Ntu` is in the unit that you make from the generic package `Ricemath_Crossflow_Mixed`. The examples call it as `Crossflow_Mixed.Crossflow_Both_Mixed_Ntu`.

```ada
function Crossflow_Both_Mixed_Ntu (Effectiveness, Cr : Real) return Result;
```

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Crossflow_Mixed.Crossflow_Both_Mixed_Ntu (0.5, 0.5);
```

### crossflow_both_mixed_peak

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**Ada call:** `Crossflow_Both_Mixed_Peak` is in the unit that you make from the generic package `Ricemath_Crossflow_Mixed`. The examples call it as `Crossflow_Mixed.Crossflow_Both_Mixed_Peak`.

```ada
function Crossflow_Both_Mixed_Peak (Cr : Real) return Peak_Result;
```

**Inputs:**

- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Crossflow_Mixed.Peak_Result := Crossflow_Mixed.Crossflow_Both_Mixed_Peak (0.5);
```


## Several equal units — shell_tube module

### series_counterflow_effectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**Ada call:** `Series_Counterflow_Effectiveness` is in the unit that you make from the generic package `Ricemath_Shell_Tube`. The examples call it as `Shell_Tube.Series_Counterflow_Effectiveness`.

```ada
function Series_Counterflow_Effectiveness (Unit_Effectiveness, Cr : Real; Units : Count) return Result;
```

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Tube.Series_Counterflow_Effectiveness (0.5, 0.5, 2);
```

### series_counterflow_unit_effectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**Ada call:** `Series_Counterflow_Unit_Effectiveness` is in the unit that you make from the generic package `Ricemath_Shell_Tube`. The examples call it as `Shell_Tube.Series_Counterflow_Unit_Effectiveness`.

```ada
function Series_Counterflow_Unit_Effectiveness (Effectiveness, Cr : Real; Units : Count) return Result;
```

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Tube.Series_Counterflow_Unit_Effectiveness (0.5, 0.5, 2);
```

### series_parallel_effectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**Ada call:** `Series_Parallel_Effectiveness` is in the unit that you make from the generic package `Ricemath_Shell_Tube`. The examples call it as `Shell_Tube.Series_Parallel_Effectiveness`.

```ada
function Series_Parallel_Effectiveness (Unit_Effectiveness, Cr : Real; Units : Count) return Result;
```

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Tube.Series_Parallel_Effectiveness (0.5, 0.5, 2);
```

### series_parallel_unit_effectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**Ada call:** `Series_Parallel_Unit_Effectiveness` is in the unit that you make from the generic package `Ricemath_Shell_Tube`. The examples call it as `Shell_Tube.Series_Parallel_Unit_Effectiveness`.

```ada
function Series_Parallel_Unit_Effectiveness (Effectiveness, Cr : Real; Units : Count) return Result;
```

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Tube.Series_Parallel_Unit_Effectiveness (0.5, 0.5, 2);
```


## Temperatures inside a device — flow module


## Mean temperature difference — lmtd module

### log_mean_temperature_difference

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**Ada call:** `Log_Mean_Temperature_Difference` is in the unit that you make from the generic package `Ricemath_Lmtd`. The examples call it as `Lmtd.Log_Mean_Temperature_Difference`.

```ada
function Log_Mean_Temperature_Difference (Dt_A, Dt_B : Real) return Result;
```

**Inputs:**

- `dt_a`: K or °C difference; first end difference; finite and greater than 0.
- `dt_b`: same difference unit; second end difference; finite and greater than 0.

**Result:** The log mean temperature difference, in the input difference unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Lmtd.Log_Mean_Temperature_Difference (30.0, 10.0);
```

### counterflow_lmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**Ada call:** `Counterflow_Lmtd` is in the unit that you make from the generic package `Ricemath_Lmtd`. The examples call it as `Lmtd.Counterflow_Lmtd`.

```ada
function Counterflow_Lmtd (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Real) return Result;
```

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Lmtd.Counterflow_Lmtd (100.0, 60.0, 20.0, 40.0);
```

### parallel_flow_lmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**Ada call:** `Parallel_Flow_Lmtd` is in the unit that you make from the generic package `Ricemath_Lmtd`. The examples call it as `Lmtd.Parallel_Flow_Lmtd`.

```ada
function Parallel_Flow_Lmtd (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Real) return Result;
```

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Lmtd.Parallel_Flow_Lmtd (100.0, 60.0, 20.0, 40.0);
```

### p_and_r

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**Ada call:** `P_And_R` is in the unit that you make from the generic package `Ricemath_Lmtd`. The examples call it as `Lmtd.P_And_R`.

```ada
function P_And_R (T_In, T_Out, T_Other_In, T_Other_Out : Real) return Pr_Result;
```

**Inputs:**

- `t_in`: °C or K; chosen stream inlet; any finite value.
- `t_out`: same temperature unit; chosen stream outlet; any finite value.
- `t_other_in`: same temperature unit; other stream inlet; any finite value.
- `t_other_out`: same temperature unit; other stream outlet; any finite value.

**Result:** A pair `[p, r]`, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Lmtd.Pr_Result := Lmtd.P_And_R (20.0, 40.0, 100.0, 60.0);
```

### mean_temperature_difference

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**Ada call:** `Mean_Temperature_Difference` is in the unit that you make from the generic package `Ricemath_Lmtd`. The examples call it as `Lmtd.Mean_Temperature_Difference`.

```ada
function Mean_Temperature_Difference (A : Ricemath_Ht_Hx.Arrangement; T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Real) return Result;
```

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** The corrected mean temperature difference in K or °C difference. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Layout : constant Ricemath_Ht_Hx.Arrangement := (Kind => Ricemath_Ht_Hx.Counterflow);
Outcome : constant Types.Result := Lmtd.Mean_Temperature_Difference (Layout, 100.0, 60.0, 20.0, 40.0);
```

### ua_from_temperatures

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**Ada call:** `Ua_From_Temperatures` is in the unit that you make from the generic package `Ricemath_Lmtd`. The examples call it as `Lmtd.Ua_From_Temperatures`.

```ada
function Ua_From_Temperatures (A : Ricemath_Ht_Hx.Arrangement; T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, Duty : Real) return Result;
```

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Layout : constant Ricemath_Ht_Hx.Arrangement := (Kind => Ricemath_Ht_Hx.Counterflow);
Outcome : constant Types.Result := Lmtd.Ua_From_Temperatures (Layout, 100.0, 60.0, 20.0, 40.0, 1000.0);
```


## Correct the temperature difference — correction module

### shell_tube_correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**Ada call:** `Shell_Tube_Correction_Factor` is in the unit that you make from the generic package `Ricemath_Correction`. The examples call it as `Correction.Shell_Tube_Correction_Factor`.

```ada
function Shell_Tube_Correction_Factor (P, R : Real; Shell_Passes : Natural) return Result;
```

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Correction factor F, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Correction.Shell_Tube_Correction_Factor (0.2, 0.5, 2);
```

### shell_tube_max_p

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**Ada call:** `Shell_Tube_Max_P` is in the unit that you make from the generic package `Ricemath_Correction`. The examples call it as `Correction.Shell_Tube_Max_P`.

```ada
function Shell_Tube_Max_P (R : Real; Shell_Passes : Natural) return Result;
```

**Inputs:**

- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** The limiting P, with no unit; use a smaller P when R is positive. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Correction.Shell_Tube_Max_P (0.5, 2);
```

### correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**Ada call:** `Correction_Factor` is in the unit that you make from the generic package `Ricemath_Correction`. The examples call it as `Correction.Correction_Factor`.

```ada
function Correction_Factor (A : Ricemath_Ht_Hx.Arrangement; P, R : Real) return Result;
```

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Layout : constant Ricemath_Ht_Hx.Arrangement := (Kind => Ricemath_Ht_Hx.Counterflow);
Outcome : constant Types.Result := Correction.Correction_Factor (Layout, 0.2, 0.5);
```


### crossflow_both_mixed_correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

**Ada call:** `Crossflow_Both_Mixed_Correction_Factor` is in the unit that you make from the generic package `Ricemath_Correction`. The examples call it as `Correction.Crossflow_Both_Mixed_Correction_Factor`.

```ada
function Crossflow_Both_Mixed_Correction_Factor (P, R : Real) return Result;
```

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** `p` or `r` is outside its range (`Invalid_Input`, `p` checked first), or P times R is at or above 1, or the heat share is above the peak of this arrangement (`No_Value`). P = 0 gives 1. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Correction.Crossflow_Both_Mixed_Correction_Factor (0.3, 0.5);
```

The test `ada/tests/correction_lmtd_tests.adb` runs this function on every row of `tests/data/both_mixed_f.tsv` and `tests/data/both_mixed_f_f32.tsv`; F agrees within 4096 eps, and the errors match.

## Select a device and find duty or size — rating module

### effectiveness

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**Ada call:** `Effectiveness` is in the unit that you make from the generic package `Ricemath_Rating`. The examples call it as `Rating.Effectiveness`.

```ada
function Effectiveness (Layout : Ricemath_Ht_Hx.Arrangement; Ntu, Cr : Real) return Types.Result;
```

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Layout : constant Ricemath_Ht_Hx.Arrangement := (Kind => Ricemath_Ht_Hx.Counterflow);
Outcome : constant Types.Result := Rating.Effectiveness (Layout, 1.5, 0.5);
```

### rate

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

**Ada call:** `Rate` is in the unit that you make from the generic package `Ricemath_Rating`. The examples call it as `Rating.Rate`.

```ada
function Rate (Layout : Ricemath_Ht_Hx.Arrangement; T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua : Real) return Rating_Result;
```

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.

**Result:** A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Layout : constant Ricemath_Ht_Hx.Arrangement := (Kind => Ricemath_Ht_Hx.Counterflow);
Outcome : constant Rating.Rating_Result := Rating.Rate (Layout, 100.0, 20.0, 2.0, 3.0, 4.0);
```

Not in this language: counterflow_temperatures_at, parallel_flow_temperatures_at, p_and_r_batch, ntu, size_ua, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite, phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate, correction_factor_u, correction_factor_propagate., log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate

The Ada library has no temperature profile, batch, sizing or float-method functions. It has the float type as a generic parameter instead.

### shell_f_p

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Ada call:** `Shell_F_P` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_F_P`.

```ada
function Shell_F_P (Ntu1, R : Real) return Result;
```

**Inputs:**

- `ntu1`: no unit; UA / Cs, shell-side heat capacity rate; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0 (may exceed 1).

**Result:** P, no unit, in [0, min(1, 1/r)]. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_F_P (1.0, 0.5);
```

### shell_f_ntu1

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Ada call:** `Shell_F_Ntu1` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_F_Ntu1`.

```ada
function Shell_F_Ntu1 (P, R : Real) return Result;
```

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_F_Ntu1 (0.4, 0.5);
```

### shell_f_correction_factor

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Ada call:** `Shell_F_Correction_Factor` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_F_Correction_Factor`.

```ada
function Shell_F_Correction_Factor (P, R : Real) return Result;
```

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit; always 1. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_F_Correction_Factor (0.4, 0.5);
```

### shell_j_p

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Ada call:** `Shell_J_P` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_J_P`.

```ada
function Shell_J_P (Ntu1, R : Real) return Result;
```

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r]. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_J_P (1.0, 0.5);
```

### shell_j_ntu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Ada call:** `Shell_J_Ntu1` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_J_Ntu1`.

```ada
function Shell_J_Ntu1 (P, R : Real) return Result;
```

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_J_Ntu1 (0.4, 0.5);
```

### shell_j_correction_factor

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Ada call:** `Shell_J_Correction_Factor` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_J_Correction_Factor`.

```ada
function Shell_J_Correction_Factor (P, R : Real) return Result;
```

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1]. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_J_Correction_Factor (0.4, 0.5);
```

### shell_j2_p

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Ada call:** `Shell_J2_P` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_J2_P`.

```ada
function Shell_J2_P (Ntu1, R : Real) return Result;
```

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, in [0, 50], with ntu1 (1 + r) at most 60.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. P rises with ntu1 to a peak, then falls. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_J2_P (1.0, 0.5);
```

### shell_j2_ntu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Ada call:** `Shell_J2_Ntu1` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_J2_Ntu1`.

```ada
function Shell_J2_Ntu1 (P, R : Real) return Result;
```

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_J2_Ntu1 (0.4, 0.5);
```

### shell_j2_correction_factor

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Ada call:** `Shell_J2_Correction_Factor` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_J2_Correction_Factor`.

```ada
function Shell_J2_Correction_Factor (P, R : Real) return Result;
```

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1]. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_J2_Correction_Factor (0.4, 0.5);
```

### shell_x_p

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Ada call:** `Shell_X_P` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_X_P`.

```ada
function Shell_X_P (Ntu1, R : Real) return Result;
```

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_X_P (1.0, 0.5);
```

### shell_x_ntu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Ada call:** `Shell_X_Ntu1` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_X_Ntu1`.

```ada
function Shell_X_Ntu1 (P, R : Real) return Result;
```

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_X_Ntu1 (0.4, 0.5);
```

### shell_x_correction_factor

**In plain words:** Gives the correction factor of a TEMA X shell.

**Ada call:** `Shell_X_Correction_Factor` is in the unit that you make from the generic package `Ricemath_Shell_Jx`. The examples call it as `Shell_Jx.Shell_X_Correction_Factor`.

```ada
function Shell_X_Correction_Factor (P, R : Real) return Result;
```

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1]. In Ada the value is `Value` of the `Result` when `Ok` is true.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. The function then returns `Ok = False` and the reason in `Failure`.

**Example:**

```ada
Outcome : constant Types.Result := Shell_Jx.Shell_X_Correction_Factor (0.4, 0.5);
```

## Example

This program is `ada/examples/hx_example.adb`. It rates a counterflow device and then shows one error. Temperatures are in degrees C. Heat capacity rates and `Ua` are in W/K. Values print with six digits after the point. An AUnit test checks that this code and this output equal the files in the repository.

<!-- code of ada/examples/hx_example.adb -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Flow;
with Ricemath_Ht_Hx;
with Ricemath_Rating;

package body Hx_Example is

   package Types is new Ricemath_Ht_Hx.Real_Types (Long_Float);
   package Flow is new Ricemath_Flow (Long_Float, Types);
   package Rating is new Ricemath_Rating (Long_Float, Types);

   LF : constant Character := ASCII.LF;

   --  A number with six digits after the point.
   function Fixed (V : Long_Float) return String is
      Buffer : String (1 .. 32);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, V, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fixed;

   function Run return String is
      Layout : constant Ricemath_Ht_Hx.Arrangement :=
        (Kind => Ricemath_Ht_Hx.Counterflow);
      --  Inlet temperatures in degrees C, heat capacity rates and UA in W/K.
      Rated  : constant Rating.Rating_Result :=
        Rating.Rate (Layout, 100.0, 20.0, 2.0, 3.0, 4.0);
      --  A negative NTU is outside the domain of the function.
      Bad    : constant Types.Result := Flow.Counterflow_Effectiveness (-1.0, 0.5);
      Text   : String (1 .. 400);
      Last   : Natural := 0;

      procedure Add (Line : String) is
      begin
         Text (Last + 1 .. Last + Line'Length + 1) := Line & LF;
         Last := Last + Line'Length + 1;
      end Add;
   begin
      if Rated.Ok then
         Add
           ("duty " & Fixed (Rated.Value.Duty)
            & " W, hot outlet " & Fixed (Rated.Value.T_Hot_Out)
            & " C, cold outlet " & Fixed (Rated.Value.T_Cold_Out) & " C");
      else
         Add ("error: " & Ricemath_Ht_Hx.Message (Rated.Failure));
      end if;
      if Bad.Ok then
         Add ("no error");
      else
         Add ("error: " & Ricemath_Ht_Hx.Message (Bad.Failure));
      end if;
      return Text (1 .. Last);
   end Run;

end Hx_Example;
```

<!-- output of ada/examples/hx_example.adb -->
```text
duty 118.368050 W, hot outlet 40.815975 C, cold outlet 59.456017 C
error: invalid input ntu: must be finite and at least 0
```

To build and run it from a clone:

```sh
gprbuild -P ada/examples/hx_example.gpr
target/ada/bin/hx_example_main
```

Set `RICEMATH_ADA_OBJ=target/ada` first so that the build writes to that folder.

## Numbers with an uncertainty (optional)

Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, what `std_dev` means and what a warning looks like.

You do not need this section to use the library. Add it when an input has a standard deviation.

Each function that has an uncertainty form in the C library has one in Ada, with the same name as the
plain function, in a `Ricemath_Measured_*` package. Each input is a `Measured` (`Value`, `Std_Dev`), in the
order of the plain function. A correlation matrix is optional; the default is the identity. `Std_Dev` 0 is
exact. Each function has such a form.

- `Ricemath_Measured_Correction`: `Shell_Tube_Correction_Factor`, `Shell_Tube_Max_P`, `Correction_Factor`, `Crossflow_Both_Mixed_Correction_Factor`.
- `Ricemath_Measured_Crossflow_Inverse`: `Crossflow_Unmixed_Ntu`.
- `Ricemath_Measured_Crossflow_Mixed`: `Crossflow_Cmax_Mixed_Effectiveness`, `Crossflow_Cmin_Mixed_Effectiveness`, `Crossflow_Both_Mixed_Effectiveness`, `Crossflow_Cmax_Mixed_Ntu`, `Crossflow_Cmin_Mixed_Ntu`, `Crossflow_Both_Mixed_Ntu`, `Crossflow_Both_Mixed_Peak`.
- `Ricemath_Measured_Crossflow_Unmixed`: `Crossflow_Unmixed_Effectiveness`, `Crossflow_Unmixed_Effectiveness_Approx`.
- `Ricemath_Measured_Flow`: `Counterflow_Effectiveness`, `Parallel_Flow_Effectiveness`, `Phase_Change_Effectiveness`.
- `Ricemath_Measured_Inverse`: `Counterflow_Ntu`, `Parallel_Flow_Ntu`, `Phase_Change_Ntu`.
- `Ricemath_Measured_Lmtd`: `Log_Mean_Temperature_Difference`, `Counterflow_Lmtd`, `Parallel_Flow_Lmtd`.
- `Ricemath_Measured_Lmtd_Arrangement`: `Mean_Temperature_Difference`, `Ua_From_Temperatures`, `P_And_R`.
- `Ricemath_Measured_Rating`: `Effectiveness`, `Ntu`, `Size_Ua`, `Rate`, `Counterflow_Temperatures_At`, `Parallel_Flow_Temperatures_At`.
- `Ricemath_Measured_Shell_Jx`: `Shell_F_P`, `Shell_F_Ntu1`, `Shell_F_Correction_Factor`, `Shell_J_P`, `Shell_J_Ntu1`, `Shell_J_Correction_Factor`, `Shell_X_P`, `Shell_X_Ntu1`, `Shell_X_Correction_Factor`, `Shell_J2_P`, `Shell_J2_Ntu1`, `Shell_J2_Correction_Factor`.
- `Ricemath_Measured_Shell_Tube`: `Shell_Tube_Effectiveness`, `Shell_Tube_Ntu`, `Series_Counterflow_Effectiveness`, `Series_Counterflow_Unit_Effectiveness`, `Series_Parallel_Effectiveness`, `Series_Parallel_Unit_Effectiveness`.

This example is `ada/examples/hx_uncertain_example_main.adb`. It gives the plain call and the call with an
uncertainty for `Counterflow_Effectiveness`.

```ada
package Plain   is new Ricemath_Flow (Long_Float, Types);
package Meas    is new Ricemath_Measured (Long_Float);
package Uncert  is new Ricemath_Measured_Flow (Long_Float, Types, Plain, Meas);
...
P : constant Types.Result := Plain.Counterflow_Effectiveness (2.0, 0.3);
U : constant Meas.Measured_Result :=
  Uncert.Counterflow_Effectiveness ((2.0, 0.02), (0.3, 0.01));
--  Meas.Value (U) = P.Value, U.Std_Dev and U.Grad (1 .. 2) are the std_dev and the gradient.
```

<!-- output of ada/examples/hx_uncertain_example_main.adb -->
```text
plain 0.813592
uncertain 0.813592 +/- 0.003376
```

How to read the note: `Meas.Image (U)` is empty when there is nothing to report. A text that starts with
`near_limit` means the call succeeded and gave the full result; the text names the input whose nominal value
plus or minus 2 `Std_Dev` leaves its range, or the seam (`cr = 1`) that lies within 2 `Std_Dev`. At a seam
with a small step the `Std_Dev` is the larger side plus the step. A seam with a large step, and a bad
`Std_Dev` (negative, infinite or NaN), give an error value. Reading `Meas.Value` of an unavailable output
raises `Unavailable_Output`.

Plain calls do not change.

## Release notes

- 0.1.1: the Ada port of the crate. It has the flow, inverse, shell-and-tube, series, crossflow, LMTD, correction and rating functions listed on this page.

## Licence

MIT or Apache-2.0, at your option.

## Technical notes

### Tests

Run the whole repository check from the root: `nice -n 10 tools/gate.sh`. Its Ada steps build the library with warnings as errors, run `gnatcheck` and `gnatprove`, and run the AUnit tests for `Float` and `Long_Float`. The tests also check that this page lists every public function and that the example is the same as the code and output above. A tool that is not installed is shown as skipped.

The coverage check `tools/check_ada_uncertainty.py` is a step of the gate: it fails when a function has no uncertainty form.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

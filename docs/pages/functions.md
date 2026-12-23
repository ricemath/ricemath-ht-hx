# ricemath-ht-hx

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you calculate how much heat moves between two flowing liquids or gases.

It also tells you how warm each flow is when it leaves.
Think of a car radiator: hot engine water gives heat to the cooler air that passes by.
A <abbr title="A device that moves heat from one flow of liquid or gas to another.">[heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger)</abbr> does this job.
You give the library the flow conditions and the size of the device. It gives back numbers that your program can use.

**What you can do with it:**

- Find the share of possible heat that a device moves with [`counterflow_effectiveness`](#counterflow_effectiveness) or [`effectiveness`](#effectiveness).
- Find how much heat moves and how warm both flows leave with [`rate`](#rate).
- Find the size a device needs for a wanted heat share with [`counterflow_ntu`](#counterflow_ntu) or [`ntu`](#ntu).
- Find the <abbr title="Conductance (UA) is the ability of the whole exchanger to pass heat, in W/K.">conductance</abbr> a device needs for a wanted heat duty with [`size_ua`](#size_ua).
- Find a <abbr title="A mean of the two end temperature differences that accounts for their change along the exchanger.">mean temperature difference</abbr> from the two end differences with [`log_mean_temperature_difference`](#log_mean_temperature_difference).
- Adjust that mean for a shell and tube device with [`shell_tube_correction_factor`](#shell_tube_correction_factor).

**Who uses it:**

- Process engineers size a cooler that must bring a hot product down to a safe temperature.
- Building engineers check that a heating or cooling coil can warm or cool the air in a building.
- Power-plant engineers check how much heat a condenser can remove from steam.
- Students and researchers compare flow arrangements in a program or a spreadsheet.

**Main topics:**

- [Effectiveness and NTU](#heat-moved-for-a-known-size--flow-shell_tube-and-crossflow-modules): the share of possible heat that a device of a known size moves; see [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
- [Inverse sizing](#size-for-a-requested-heat-share--flow_inverse-shell_tube-and-crossflow-modules): the size needed for a share that you request; see [heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger).
- [Several equal units](#several-equal-units--shell_tube-module): units joined in a row; see [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
- [Temperatures inside a device](#temperatures-inside-a-device--flow-module): the temperature of each flow along the device; see [temperature](https://en.wikipedia.org/wiki/Temperature).
- [Mean temperature difference](#mean-temperature-difference--lmtd-module): one average difference that drives the heat; see [log mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
- [Correction factor](#correct-the-temperature-difference--correction-module): an adjustment for flow arrangements other than counterflow; see [heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger).
- [Select a device and find duty or size](#select-a-device-and-find-duty-or-size--rating-module): one call for any supported arrangement; see [heat transfer](https://en.wikipedia.org/wiki/Heat_transfer).
- [Number operations](#number-operations--float-trait): the number tools that the calculations use; see [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).

**A short worked example:** Hot water at 80 °C and cold water at 20 °C flow in opposite directions (counterflow). Each stream has a heat capacity rate of 1000 W/K, so Cr is 1. The conductance is 1000 W/K, so NTU is 1000 / 1000 = 1. For counterflow with Cr = 1, effectiveness is NTU / (1 + NTU) = 0.5. The largest possible duty is 1000 W/K × (80 − 20) K = 60000 W, so the heat duty is 0.5 × 60000 W = 30000 W. Each stream changes by 30000 W / 1000 W/K = 30 K, so the hot water leaves at 50 °C and the cold water leaves at 50 °C. The function [`rate`](#rate) gives these results.

## Words to know

- **Stream:** one flow of liquid or gas through the exchanger.
- **Inlet and outlet:** the places where a stream enters and leaves the exchanger.
- **[Temperature](https://en.wikipedia.org/wiki/Temperature):** a measure of how hot a stream is, for example in degrees Celsius (°C).
- **Temperature difference:** the amount by which two temperatures differ, in kelvins (K) or degrees Celsius.
- **[Heat duty](https://en.wikipedia.org/wiki/Heat_transfer):** heat moved per second, for example in watts (W).
- **[Heat capacity rate](https://en.wikipedia.org/wiki/Heat_capacity_rate):** heat needed per second to warm a stream by one degree, for example in W/K.
- **Cmin and Cmax:** the smaller and larger heat capacity rates of the two streams.
- **Capacity ratio (Cr):** Cmin divided by Cmax, with no unit.
- **Conductance (UA):** the ability of the whole exchanger to pass heat, for example in W/K.
- **[Number of transfer units (NTU)](https://en.wikipedia.org/wiki/NTU_method):** conductance divided by Cmin, a measure of exchanger size with no unit.
- **[Effectiveness](https://en.wikipedia.org/wiki/Heat_exchanger_effectiveness):** the actual heat duty divided by the largest possible duty for the inlet conditions.
- **[Counterflow](https://en.wikipedia.org/wiki/Counterflow):** the two streams move in opposite directions.
- **Parallel flow:** the two streams move in the same direction.
- **[Crossflow](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger):** the two streams move across each other's direction.
- **Mixed stream:** a stream that can mix across its width inside the exchanger.
- **Unmixed stream:** a stream kept in separate channels across its width inside the exchanger.
- **[Phase change](https://en.wikipedia.org/wiki/Phase_transition):** a liquid becomes a gas, or a gas becomes a liquid, at a fixed temperature in this model.
- **[Shell and tube](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger):** one stream moves inside tubes and the other moves around them inside a casing.
- **Shell pass:** one passage through a casing; this library models equal casings in counterflow series.
- **Tube pass:** one passage through the tubes; each casing here has an even number of tube passes.
- **Series:** several exchanger units connected so each stream passes through them in turn.
- **[Log mean temperature difference (LMTD)](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference):** a mean of the two end temperature differences that accounts for their change along an exchanger.
- **Correction factor (F):** a number that adjusts counterflow LMTD for another flow arrangement.
- **P:** the temperature change of a chosen stream divided by the difference between the other inlet and its inlet.
- **R:** the temperature change of the other stream divided by that of the chosen stream.
- **Arrangement:** the selected flow direction and mixing pattern.
- **[Finite number](https://en.wikipedia.org/wiki/Finite_number):** a number that is neither infinity nor NaN, the special value for an undefined number.
- **[Floating point](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a computer number format with limited accuracy; Rust offers `f32` and the more precise `f64` here.
- **Float:** the Rust trait that supplies number operations for `f32` and `f64`.
- **[Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) and [exponential](https://en.wikipedia.org/wiki/Exponential_function):** inverse number operations based on the mathematical constant e, about 2.718.
- **libm:** the math package used for square roots, logarithms and exponentials.
- **Solver:** a calculation that tries successive values until it finds the requested answer.

## How the parts fit together

- **Start with a choice of arrangement.** The [arrangement](https://en.wikipedia.org/wiki/Heat_exchanger) (counterflow, parallel flow, crossflow or shell and tube) decides which function you call.
- **Effectiveness group.** The functions in [Heat moved for a known size](#heat-moved-for-a-known-size--flow-shell_tube-and-crossflow-modules) take NTU and Cr. They return effectiveness.
- **Inverse group.** The functions in [Size for a requested heat share](#size-for-a-requested-heat-share--flow_inverse-shell_tube-and-crossflow-modules) take effectiveness and Cr. They return NTU. They undo the effectiveness group.
- **Several equal units.** The functions in [Several equal units](#several-equal-units--shell_tube-module) take the same inputs as the shell-and-tube functions and return the result for units in series.
- **Temperatures inside a device.** The functions in [Temperatures inside a device](#temperatures-inside-a-device--flow-module) take the inlet temperatures, the heat capacity rates, UA and a position, and give both stream temperatures at that position.
- **Temperature-difference group.** The functions in [Mean temperature difference](#mean-temperature-difference--lmtd-module) turn measured inlet and outlet temperatures into LMTD, P, R and UA. The [correction group](#correct-the-temperature-difference--correction-module) takes P and R and returns F.
- **Rating group.** The functions in [Select a device and find duty or size](#select-a-device-and-find-duty-or-size--rating-module) call the groups above for you.
- **Usual order for rating a known device:** compute Cr from the two heat capacity rates, compute NTU from UA and Cmin, call an effectiveness function, then multiply effectiveness by Cmin and the inlet temperature difference to get the duty. [`rate`](#rate) does all of this in one call.
- **Usual order for sizing a new device:** choose the duty and the inlet temperatures, compute the needed effectiveness, call an NTU function, then multiply NTU by Cmin to get UA. [`size_ua`](#size_ua) does all of this in one call.
- **Alternative with LMTD:** compute the counterflow LMTD, multiply it by F from the correction group, then use duty = UA × F × LMTD to get duty or UA.
- **Number operations.** The `Float` functions support every group; you rarely call them yourself.

Use one temperature scale for all temperatures in a call.
Use compatible units for duty, conductance and heat capacity rates.
The units below use W and K as an example; the library does not convert units.
Every heat-exchanger function returns `Ok(result)` or an `Error`.
`InvalidInput` names an input outside its allowed range.
`NoValue` means that no finite answer is available for those inputs.
`NoConvergence` means that a solver reached its step limit.
The `Float` operations return values directly and do not return these errors.
Function headers use Rust names; some functions need their module path as shown by the group.

## Heat moved for a known size — flow, shell_tube and crossflow modules

### counterflow_effectiveness

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### parallel_flow_effectiveness

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the parallel-flow exponential relation.

### phase_change_effectiveness

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the zero-capacity-ratio exponential relation.

### shell_tube_effectiveness

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Computes one shell and combines equal shells in counterflow series.

### crossflow_unmixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite in [0, 1000000].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### crossflow_unmixed_effectiveness_approx

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### crossflow_cmax_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the Cmax-mixed exponential relation.

### crossflow_cmin_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the Cmin-mixed exponential relation.

### crossflow_both_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

## Size for a requested heat share — flow_inverse, shell_tube and crossflow modules

### counterflow_ntu

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.

**Method:** Uses the inverse counterflow relation with a logarithm.

### parallel_flow_ntu

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`.

**Method:** Uses the inverse parallel-flow logarithmic relation.

### phase_change_ntu

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.

**Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### shell_tube_ntu

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`.

**Method:** Undoes the shell combination and then the one-shell relation.

### crossflow_unmixed_ntu

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit.

**Method:** Solves the exact forward series for NTU within its input limit.

### crossflow_cmax_mixed_ntu

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`.

**Method:** Uses the inverse Cmax-mixed logarithmic relation.

### crossflow_cmin_mixed_ntu

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`.

**Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### crossflow_both_mixed_ntu

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit.

**Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### crossflow_both_mixed_peak

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**Inputs:**

- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit.

**Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

## Several equal units — shell_tube module

### series_counterflow_effectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.

**Method:** Uses the counterflow series combination.

### series_counterflow_unit_effectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.

**Method:** Uses the counterflow series combination in reverse.

### series_parallel_effectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.

**Method:** Uses the parallel series combination.

### series_parallel_unit_effectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.

**Method:** Uses the parallel series combination in reverse.

## Temperatures inside a device — flow module

### counterflow_temperatures_at

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply.

**Method:** Uses the rating result and the temperature profile for counterflow.

### parallel_flow_temperatures_at

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply.

**Method:** Uses the rating result and the temperature profile for parallel flow.

## Mean temperature difference — lmtd module

### log_mean_temperature_difference

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**Inputs:**

- `dt_a`: K or °C difference; first end difference; finite and greater than 0.
- `dt_b`: same difference unit; second end difference; finite and greater than 0.

**Result:** The log mean temperature difference, in the input difference unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses a logarithmic mean with a separate form for equal differences.

### counterflow_lmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0.

**Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### parallel_flow_lmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0.

**Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### p_and_r

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**Inputs:**

- `t_in`: °C or K; chosen stream inlet; any finite value.
- `t_out`: same temperature unit; chosen stream outlet; any finite value.
- `t_other_in`: same temperature unit; other stream inlet; any finite value.
- `t_other_out`: same temperature unit; other stream outlet; any finite value.

**Result:** A pair `[p, r]`, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative.

**Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### p_and_r_batch

**In plain words:** Runs `p_and_r` for many sets of four temperatures in one call. Each result has the same bits as the single call. A bad set gives its own error and does not stop the others.

**Inputs:**

- `t_in`, `t_out`, `t_other_in`, `t_other_out`: slices of temperatures, as for `p_and_r`; all must have the same length.
- `out`: a slice of results with that same length.

**Result:** Fills `out` with one `[p, r]` pair or one error for each set. A wrong slice length gives a length error and writes nothing.

**It fails when:** A slice length differs from the others. A bad set of values gives the error of `p_and_r` in its own place.

**Method:** Runs the single call for each set, in chunks of at most 64 sets. Batch functions are in the Rust library only.

### mean_temperature_difference

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** The corrected mean temperature difference in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.

**Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

### ua_from_temperatures

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.

**Method:** Divides duty by the corrected mean temperature difference.

## Correct the temperature difference — correction module

### shell_tube_correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit.

**Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### shell_tube_max_p

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**Inputs:**

- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** The limiting P, with no unit; use a smaller P when R is positive.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Finds the one-shell limit and combines the equal shells.

### correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit.

**Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

### crossflow_both_mixed_correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit.

**It fails when:** `p` or `r` is outside its range (`InvalidInput`), or the requested heat share is at or above 1 or above the peak of this arrangement (`NoValue`). P = 0 gives 1.

**Example:** `crossflow_both_mixed_correction_factor(0.3_f64, 0.5)` gives a value in (0, 1].

**Method:** The ratio of the counterflow NTU to the rising-branch both-mixed NTU at the same heat share and capacity ratio.

## Select a device and find duty or size — rating module

### effectiveness

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000.

**Method:** Calls the effectiveness function for the selected arrangement.

### rate

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.

**Result:** A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000.

**Method:** Computes effectiveness and applies the heat balance to both streams.

### ntu

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit.

**Method:** Calls the inverse function for the selected arrangement.

### size_ua

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K.

**It fails when:** An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit.

**Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

## Number operations — Float trait

### from_f64

**In plain words:** Converts a number to the number type used by your calculation. Use it to supply a constant to code that accepts either float type.

**Inputs:**

- `v`: any f64 value; units follow the quantity.

**Result:** The nearest value in the target type; a value too large for f32 becomes infinity.

**It fails when:** It returns no Error; NaN stays NaN.

**Method:** Rounds to the target format with ties to even.

### to_f64

**In plain words:** Converts your number to the wider number format. Use it when you need an f64 value.

**Inputs:**

- `self`: any Float value; units follow the quantity.

**Result:** The value as f64, with no rounding loss.

**It fails when:** It returns no Error.

**Method:** Converts f32 exactly or keeps f64 unchanged.

### abs

**In plain words:** Removes the minus sign from a number. Use it to compare the size of a temperature difference or an error.

**Inputs:**

- `self`: any Float value; units follow the quantity.

**Result:** The magnitude in the same unit.

**It fails when:** It returns no Error; NaN remains NaN.

**Method:** Clears the sign bit.

### min

**In plain words:** Selects the smaller of two numbers. Use it to choose the smaller heat capacity rate.

**Inputs:**

- `self`: any Float value.
- `other`: any Float value in the same unit.

**Result:** The smaller value, or `other` when the comparison is false, including a NaN input.

**It fails when:** It returns no Error.

**Method:** Compares self with other and selects a value.

### max

**In plain words:** Selects the larger of two numbers. Use it to choose the larger heat capacity rate.

**Inputs:**

- `self`: any Float value.
- `other`: any Float value in the same unit.

**Result:** The larger value, or `other` when the comparison is false, including a NaN input.

**It fails when:** It returns no Error.

**Method:** Compares self with other and selects a value.

### sqrt

**In plain words:** Finds the number whose square gives your input. Use it when a relation needs a square root.

**Inputs:**

- `self`: any Float value; a real square root needs a nonnegative value.

**Result:** The square root; its unit is the square root of the input unit.

**It fails when:** It returns no Error; a negative input gives NaN.

**Method:** Calls the libm square-root operation.

### exp

**In plain words:** Finds the natural exponential of your number. Use it for changes that depend on the current temperature difference.

**Inputs:**

- `self`: any Float value, with no unit.

**Result:** The exponential, with no unit.

**It fails when:** It returns no Error; overflow gives infinity and NaN gives NaN.

**Method:** Calls the libm exponential operation.

### exp_m1

**In plain words:** Finds the natural exponential less one. Use it when the input is small and subtracting one would lose accuracy.

**Inputs:**

- `self`: any Float value, with no unit.

**Result:** The exponential less one, with no unit.

**It fails when:** It returns no Error; overflow gives infinity and NaN gives NaN.

**Method:** Calls the libm expm1 operation.

### ln

**In plain words:** Finds the natural logarithm of a number. Use it to undo a natural exponential.

**Inputs:**

- `self`: any Float value, with no unit; a finite real result needs a value greater than 0.

**Result:** The natural logarithm, with no unit.

**It fails when:** It returns no Error; zero gives negative infinity and a negative input gives NaN.

**Method:** Calls the libm logarithm operation.

### ln_1p

**In plain words:** Finds the natural logarithm after adding one to your number. Use it for small changes where adding one first would lose accuracy.

**Inputs:**

- `self`: any Float value, with no unit; a finite real result needs a value greater than -1.

**Result:** The natural logarithm of one plus the input, with no unit.

**It fails when:** It returns no Error; -1 gives negative infinity and an input below -1 gives NaN.

**Method:** Calls the libm log1p operation.

### is_nan

**In plain words:** Checks whether a number marks an undefined result. Use it before using a result from a direct number operation.

**Inputs:**

- `self`: any Float value; any unit.

**Result:** True for NaN and false otherwise, with no unit.

**It fails when:** It returns no Error.

**Method:** Uses the number format NaN check.

### is_finite

**In plain words:** Checks whether a number can be used as a finite input. Use it to reject infinity and undefined results.

**Inputs:**

- `self`: any Float value; any unit.

**Result:** True when the number is neither infinity nor NaN, with no unit.

**It fails when:** It returns no Error.

**Method:** Uses the number format finite-value check.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### shell_f_p

**Availability:** Rust only.

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Inputs:**

- `ntu1`: no unit; UA / Cs, shell-side heat capacity rate; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0 (may exceed 1).

**Result:** P, no unit, in [0, min(1, 1/r)].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow relation at ntu1 and r.

### shell_f_ntu1

**Availability:** Rust only.

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Inverse counterflow relation.

### shell_f_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit; always 1.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Checks the range, then returns 1.

### shell_j_p

**Availability:** Rust only.

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow half and parallel-flow half, each at ntu1 and r/2; shell outlets mixed.

### shell_j_ntu1

**Availability:** Rust only.

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Bracketed root search on the increasing relation of shell_j_p.

### shell_j_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow ntu1 divided by the J ntu1.

### shell_j2_p

**Availability:** Rust only.

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, in [0, 50], with ntu1 (1 + r) at most 60.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. P rises with ntu1 to a peak, then falls.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Coupled balances of both shell halves and both tube passes, solved with a 3 by 3 matrix exponential.

### shell_j2_ntu1

**Availability:** Rust only.

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Golden-section search for the peak of shell_j2_p, then a bracketed root search below it.

### shell_j2_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow ntu1 divided by the J two-pass ntu1.

### shell_x_p

**Availability:** Rust only.

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** crossflow_unmixed_effectiveness at (ntu1, r) for r <= 1; at (ntu1 r, 1/r) divided by r above.

### shell_x_ntu1

**Availability:** Rust only.

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** crossflow_unmixed_ntu with the same conversion.

### shell_x_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA X shell.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow ntu1 divided by the X ntu1.

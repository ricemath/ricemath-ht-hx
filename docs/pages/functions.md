# ricemath-ht-hx

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

## In plain words

This library helps you calculate how much heat moves between two flowing liquids or gases.

It also tells you how warm each flow is when it leaves.
Think of a car radiator: hot engine water gives heat to the cooler air that passes by.
A <abbr title="A device that moves heat from one flow of liquid or gas to another.">[heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger)</abbr> does this job.
You give the library the flow conditions and the size of the device. It gives back numbers that your program can use.

Terms have short definitions on first use.
The [glossary](#words-to-know) also gives visible definitions when hover text is unavailable.
Wikipedia links offer background reading; the method and limit descriptions below follow this library's implementation.

**What you can do with it:**

- Give measured inputs and get the uncertainty of the result: read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md), and the uncertain form in each function below.
- Find the share of possible heat that a device moves with [`counterflow_effectiveness`](#counterflow_effectiveness) or [`effectiveness`](#effectiveness).
- Find how much heat moves and how warm both flows leave with [`rate`](#rate).
- Find the size a device needs for a wanted heat share with [`counterflow_ntu`](#counterflow_ntu) or [`ntu`](#ntu).
- Find the <abbr title="Conductance (UA) is the ability of the whole exchanger to pass heat, in W/K.">conductance</abbr> a device needs for a wanted <abbr title="heat moved per second">heat duty</abbr> with [`size_ua`](#size_ua).
- Find a <abbr title="A mean of the two end temperature differences that accounts for their change along the exchanger.">mean temperature difference</abbr> from the two end differences with [`log_mean_temperature_difference`](#log_mean_temperature_difference).
- Adjust that mean for a <abbr title="One stream flows inside tubes; the other flows around them inside a casing.">shell and tube</abbr> device with [`shell_tube_correction_factor`](#shell_tube_correction_factor).

**Who uses it:**

- Process engineers size a cooler that must bring a hot product down to a safe <abbr title="a measure of how hot something is">temperature</abbr>.
- Building engineers check that a heating or cooling coil can warm or cool the air in a building.
- Power-plant engineers check how much heat a condenser can remove from steam.
- Students and researchers compare flow arrangements in a program or a spreadsheet.

**Main topics:**

- [Effectiveness and NTU](#heat-moved-for-a-known-size--flow-shell_tube-and-crossflow-modules): the share of possible heat that a device of a known size moves; see [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
- [Inverse sizing](#size-for-a-requested-heat-share--flow_inverse-shell_tube-and-crossflow-modules): the size needed for a share that you request; see [heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger).
- [Several equal units](#several-equal-units--shell_tube-module): units joined in a row; see [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
- [Temperatures inside a device](#temperatures-inside-a-device--flow-module): the temperature of each flow along the device; see [temperature](https://en.wikipedia.org/wiki/Temperature).
- [Mean temperature difference](#mean-temperature-difference--lmtd-module): one average difference that drives the heat; see [log mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
- <abbr title="a multiplier that adjusts counterflow LMTD for another flow pattern">[Correction factor](#correct-the-temperature-difference--correction-module)</abbr>: an adjustment for flow arrangements other than <abbr title="the streams move in opposite directions">counterflow</abbr>; see [heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger).
- [Select a device and find duty or size](#select-a-device-and-find-duty-or-size--rating-module): one call for any supported <abbr title="the chosen stream direction and mixing pattern">arrangement</abbr>; see [heat transfer](https://en.wikipedia.org/wiki/Heat_transfer).
- [Number operations](#number-operations--float-trait): the number tools that the calculations use; see [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).

**A short worked example:** Hot water at 80 °C and cold water at 20 °C flow in opposite directions (counterflow). Each <abbr title="one flow of liquid or gas through the exchanger">stream</abbr> has a <abbr title="heat needed per second to warm a stream by one degree">heat capacity rate</abbr> of 1000 W/K, so <abbr title="the smaller heat capacity rate divided by the larger one">Cr</abbr> is 1. The conductance is 1000 W/K, so <abbr title="number of transfer units: conductance divided by the smaller heat capacity rate">NTU</abbr> is 1000 / 1000 = 1. For counterflow with Cr = 1, <abbr title="actual heat duty divided by the largest possible duty for the inlet conditions">effectiveness</abbr> is NTU / (1 + NTU) = 0.5. The largest possible duty is 1000 W/K × (80 − 20) K = 60000 W, so the heat duty is 0.5 × 60000 W = 30000 W. Each stream changes by 30000 W / 1000 W/K = 30 K, so the hot water leaves at 50 °C and the cold water leaves at 50 °C. The function [`rate`](#rate) gives these results.

## How the parts fit together

![Rating goes from conductance to duty and outlet temperatures; sizing goes from required duty to conductance.](../images/rating-and-sizing.svg)

The top row follows [`rate`](#rate): known conductance gives NTU, then effectiveness, then duty and outlets.
The bottom row follows [`size_ua`](#size_ua): required duty gives effectiveness, then NTU, then conductance.
These steps are also listed below, so the map is usable without the picture.

- **Start with a choice of arrangement.** The [arrangement](https://en.wikipedia.org/wiki/Heat_exchanger) (counterflow, <abbr title="the streams move in the same direction">parallel flow</abbr>, <abbr title="the streams move across one another">crossflow</abbr> or shell and tube) decides which function you call.
- **Effectiveness group.** The functions in [Heat moved for a known size](#heat-moved-for-a-known-size--flow-shell_tube-and-crossflow-modules) take NTU and Cr. They return effectiveness.
- **<abbr title="a calculation that works backward from a result to the input that produces it">Inverse</abbr> group.** The functions in [Size for a requested heat share](#size-for-a-requested-heat-share--flow_inverse-shell_tube-and-crossflow-modules) take effectiveness and Cr. They return NTU. They undo the effectiveness group.
- **Several equal units.** The functions in [Several equal units](#several-equal-units--shell_tube-module) take the same inputs as the <abbr title="an exchanger with one stream in tubes and another around them in a casing">shell-and-tube</abbr> functions and return the result for units in series.
- **Temperatures inside a device.** The functions in [Temperatures inside a device](#temperatures-inside-a-device--flow-module) take the <abbr title="where a stream enters">inlet</abbr> temperatures, the heat capacity rates, <abbr title="whole-device conductance">UA</abbr> and a position, and give both stream temperatures at that position.
- **Temperature-difference group.** The functions in [Mean temperature difference](#mean-temperature-difference--lmtd-module) turn measured inlet and <abbr title="where a stream leaves">outlet</abbr> temperatures into <abbr title="log mean temperature difference: the logarithmic mean of the two end gaps">LMTD</abbr>, <abbr title="The chosen stream temperature change divided by its difference from the other inlet.">P</abbr>, <abbr title="The other stream temperature change divided by the chosen stream temperature change.">R</abbr> and UA. The [correction group](#correct-the-temperature-difference--correction-module) takes P and R and returns F.
- **Rating group.** The functions in [Select a device and find duty or size](#select-a-device-and-find-duty-or-size--rating-module) call the groups above for you.
- **Usual order for rating a known device:** compute Cr from the two heat capacity rates, compute NTU from UA and <abbr title="the smaller of the two heat capacity rates">Cmin</abbr>, call an effectiveness function, then multiply effectiveness by Cmin and the inlet temperature difference to get the duty. [`rate`](#rate) does all of this in one call.
- **Usual order for sizing a new device:** choose the duty and the inlet temperatures, compute the needed effectiveness, call an NTU function, then multiply NTU by Cmin to get UA. [`size_ua`](#size_ua) does all of this in one call.
- **Alternative with LMTD:** compute the counterflow LMTD, multiply it by F from the correction group, then use duty = UA × F × LMTD to get duty or UA.
- **Number operations.** The `Float` functions support every group; you rarely call them yourself.

Use one temperature scale for all temperatures in a call.
Use compatible units for duty, conductance and heat capacity rates.
The units below use W and K as an example; the library does not convert units.
Every heat-exchanger function returns `Ok(result)` or an `Error`.
`InvalidInput` names an input outside its allowed range.
`NoValue` means that no <abbr title="neither infinity nor NaN">finite</abbr> answer is available for those inputs.
`NoConvergence` means that a <abbr title="a calculation that tries successive inputs to find a requested result">solver</abbr> reached its step limit.
The `Float` operations return values directly and do not return these errors.
Function headers use Rust names; some functions need their module path as shown by the group.

## Heat moved for a known size — flow, shell_tube and crossflow modules

A <abbr title="One passage through a casing.">shell pass</abbr> is one passage through a casing.
A <abbr title="One passage through the tubes.">tube pass</abbr> is one passage through the tubes.
The shell_tube functions model one shell pass and an even number of tube passes per casing.
In a <abbr title="One stream changes between liquid and gas while its temperature stays fixed in this model.">phase change</abbr>, one stream boils or condenses at a fixed temperature.

### counterflow_effectiveness

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**More detail:** The returned share multiplies the largest possible duty to give actual duty. The [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method) uses an <abbr title="the mathematical constant e raised to a power">exponential</abbr> for unequal capacity rates. At equal rates the share is NTU divided by one plus NTU, which avoids division by a vanishing difference.

**How it fits:** Use this result in the <abbr title="heat lost by the hot stream equals heat gained by the cold stream in this model">heat balance</abbr> performed by [`rate`](#rate). Use [`counterflow_ntu`](#counterflow_ntu) to work backward from a required share.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the counterflow relation with a separate form for equal capacity rates.

**Sources:** how it works: [method section](../methods/flow.md#counterflow_effectiveness). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`counterflow_effectiveness_u`](#counterflow_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near cr = 1 (formula changes to ntu / (1 + ntu)) the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** [`counterflow_effectiveness_u`](#counterflow_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at cr = 1 (formula changes to ntu / (1 + ntu)): a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### parallel_flow_effectiveness

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**More detail:** The result is the fraction of possible duty for streams that enter at the same end. The [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method) subtracts an exponential from one and divides by one plus Cr. For positive Cr the share approaches one divided by one plus Cr as NTU grows.

**How it fits:** Compare with [`counterflow_effectiveness`](#counterflow_effectiveness) for opposite flow directions. Use [`parallel_flow_ntu`](#parallel_flow_ntu) for sizing.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the parallel-flow exponential relation.

**Sources:** how it works: [method section](../methods/flow.md#parallel_flow_effectiveness). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`parallel_flow_effectiveness_u`](#parallel_flow_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near see the branch on 1 + cr in the body the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** [`parallel_flow_effectiveness_u`](#parallel_flow_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at see the branch on 1 + cr in the body: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### phase_change_effectiveness

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**More detail:** The result describes a stream exchanging heat with a fixed-temperature partner. The [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method) gives one minus the exponential of negative NTU. The implementation uses the <abbr title="exp_m1: computes exp(x) minus 1 accurately near zero">small-argument exponential operation</abbr> to retain accuracy when NTU is small.

**How it fits:** Every arrangement reduces to this relation at Cr = 0. Use [`phase_change_ntu`](#phase_change_ntu) to find the size from the share.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the zero-capacity-ratio exponential relation.

**Sources:** how it works: [method section](../methods/flow.md#phase_change_effectiveness). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`phase_change_effectiveness_u`](#phase_change_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near ntu = 0 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** [`phase_change_effectiveness_u`](#phase_change_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at ntu = 0: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### shell_tube_effectiveness

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**More detail:** The result covers the whole set of equal casings. The [shell-and-tube model](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger) first evaluates one casing at total NTU divided by the shell count. It then joins their temperature balances in opposite stream order, with a separate form at Cr = 1.

**How it fits:** Use [`shell_tube_ntu`](#shell_tube_ntu) to find the total size needed. For units whose individual heat shares are already known, use [`series_counterflow_effectiveness`](#series_counterflow_effectiveness).

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Computes one shell and combines equal shells in counterflow series.

**Sources:** how it works: [method section](../methods/shell_tube.md#shell_tube_effectiveness). Kind: published. Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly; Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_tube_effectiveness_u`](#shell_tube_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near cr = 0 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason); near d = 0, cr = 1 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** [`shell_tube_effectiveness_u`](#shell_tube_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at cr = 0: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason); seam at d = 0, cr = 1: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### crossflow_unmixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**More detail:** The result accounts for temperature variation across both streams. The exact [crossflow model](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger) adds positive terms formed from <abbr title="sums of Poisson probabilities above a chosen count, used to evaluate the exact crossflow series">Poisson tails</abbr>. Weights measured relative to the largest <abbr title="the relative size of a term in a sum">weight</abbr> keep the sum usable at large NTU. Both number formats use an <abbr title="the 64-bit floating-point format">f64</abbr> calculation, with NTU limited to 1000000.

**How it fits:** Use [`crossflow_unmixed_ntu`](#crossflow_unmixed_ntu) for the matching inverse. Use [`crossflow_unmixed_effectiveness_approx`](#crossflow_unmixed_effectiveness_approx) for a quicker estimate.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite in [0, 1000000].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

**Sources:** how it works: [method section](../methods/crossflow_unmixed.md#crossflow_unmixed_effectiveness). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_unmixed_effectiveness_u`](#crossflow_unmixed_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near ntu > 1e6 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason); near cr < epsilon the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason); near series regime the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** `crossflow_unmixed_effectiveness_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at ntu > 1e6: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason); seam at cr < epsilon: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason); seam at series regime: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### crossflow_unmixed_effectiveness_approx

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**More detail:** The result estimates the share without summing the exact series. This [effectiveness–NTU approximation](https://en.wikipedia.org/wiki/NTU_method) combines exponentials with NTU raised to powers 0.22 and 0.78. It is evaluated in f64 for both number formats. Its absolute difference from the exact series is below 0.04 on the tested grid through NTU = 50; this is not a bound for every accepted input.

**How it fits:** Use [`crossflow_unmixed_effectiveness`](#crossflow_unmixed_effectiveness) when the exact model is needed. Its inverse is [`crossflow_unmixed_ntu`](#crossflow_unmixed_ntu), which inverts the exact series rather than this estimate.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

**Sources:** how it works: [method section](../methods/crossflow_unmixed.md#crossflow_unmixed_effectiveness_approx). Kind: published. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: gap: published formula; nobody read the source (read: none).

**Uncertain form:** [`crossflow_unmixed_effectiveness_approx_u`](#crossflow_unmixed_effectiveness_approx_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `crossflow_unmixed_effectiveness_approx_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### crossflow_cmax_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**More detail:** The result assumes the larger-capacity stream mixes across its width. The [effectiveness–NTU relation](https://en.wikipedia.org/wiki/NTU_method) applies two exponential heat-balance steps and divides by Cr. A separate zero-Cr case avoids division by zero.

**How it fits:** Use [`crossflow_cmax_mixed_ntu`](#crossflow_cmax_mixed_ntu) to size this arrangement. Choose [`crossflow_cmin_mixed_effectiveness`](#crossflow_cmin_mixed_effectiveness) when the smaller-capacity stream mixes instead.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the Cmax-mixed exponential relation.

**Sources:** how it works: [method section](../methods/crossflow_mixed.md#crossflow_cmax_mixed_effectiveness). Kind: published. Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly; Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_cmax_mixed_effectiveness_u`](#crossflow_cmax_mixed_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near cr < epsilon the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** `crossflow_cmax_mixed_effectiveness_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at cr < epsilon: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### crossflow_cmin_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**More detail:** The result assumes the smaller-capacity stream mixes across its width. The [effectiveness–NTU relation](https://en.wikipedia.org/wiki/NTU_method) combines two exponential steps with Cr inside the inner step. Small-argument exponential operations preserve small heat shares, and Cr = 0 uses the phase-change limit.

**How it fits:** Use [`crossflow_cmin_mixed_ntu`](#crossflow_cmin_mixed_ntu) for sizing. Compare with [`crossflow_cmax_mixed_effectiveness`](#crossflow_cmax_mixed_effectiveness) if the other stream mixes.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the Cmin-mixed exponential relation.

**Sources:** how it works: [method section](../methods/crossflow_mixed.md#crossflow_cmin_mixed_effectiveness). Kind: published. Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly; Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_cmin_mixed_effectiveness_u`](#crossflow_cmin_mixed_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near cr < epsilon the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** `crossflow_cmin_mixed_effectiveness_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at cr < epsilon: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### crossflow_both_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**More detail:** The result can fall after reaching a largest heat share. The [effectiveness–NTU relation](https://en.wikipedia.org/wiki/NTU_method) combines the reciprocals of two exponential heat-transfer terms and subtracts the reciprocal of NTU. At small NTU the code uses a <abbr title="a sum of terms made from successive powers of a number">power series</abbr> to avoid subtracting large nearly equal terms.

**How it fits:** Find the turning point with [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak). Use [`crossflow_both_mixed_ntu`](#crossflow_both_mixed_ntu) only for the rising part of the curve.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

**Sources:** how it works: [method section](../methods/crossflow_mixed.md#crossflow_both_mixed_effectiveness). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_both_mixed_effectiveness_u`](#crossflow_both_mixed_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near ntu = 0 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** `crossflow_both_mixed_effectiveness_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at ntu = 0: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

## Size for a requested heat share — flow_inverse, shell_tube and crossflow modules

### counterflow_ntu

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**More detail:** The result is the size measure that produces the requested share. The inverse [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method) uses a <abbr title="the power to which a base must be raised to obtain a number; natural logarithms use base e">logarithm</abbr>, with the ratio of effectiveness to its remaining share at Cr = 1. Effectiveness 1 requires an unbounded size, so it has no finite result.

**How it fits:** Check the result with [`counterflow_effectiveness`](#counterflow_effectiveness). Use [`size_ua`](#size_ua) to include the inlet conditions and return conductance directly.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.

**Method:** Uses the inverse counterflow relation with a logarithm.

**Sources:** how it works: [method section](../methods/flow_inverse.md#counterflow_ntu). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`counterflow_ntu_u`](#counterflow_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at effectiveness = 1 the plain call fails, so this is an error edge and the call gives an error; near cr = 1 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** `counterflow_ntu_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at effectiveness = 1 the plain call fails, so the call gives an error and no jump; seam at cr = 1: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### parallel_flow_ntu

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**More detail:** The result is the size measure for the requested same-direction heat share. The inverse [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method) takes the negative logarithm of the remaining temperature-gap fraction and divides by one plus Cr. A target at or above one divided by one plus Cr has no finite size.

**How it fits:** Check with [`parallel_flow_effectiveness`](#parallel_flow_effectiveness). Compare with [`counterflow_ntu`](#counterflow_ntu) to assess an opposite-direction alternative.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`.

**Method:** Uses the inverse parallel-flow logarithmic relation.

**Sources:** how it works: [method section](../methods/flow_inverse.md#parallel_flow_ntu). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`parallel_flow_ntu_u`](#parallel_flow_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at effectiveness at 1 / (1 + cr) the plain call fails, so this is an error edge and the call gives an error.

**Uncertain form:** `parallel_flow_ntu_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at effectiveness at 1 / (1 + cr) the plain call fails, so the call gives an error and no jump.

### phase_change_ntu

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**More detail:** The returned size applies when one stream stays at a fixed temperature. The inverse [effectiveness–NTU relation](https://en.wikipedia.org/wiki/NTU_method) is the negative natural logarithm of one minus effectiveness. The implementation uses the <abbr title="ln_1p: computes ln(1 + x) accurately near zero">small-argument logarithm operation</abbr> for accuracy near zero, while effectiveness 1 has no finite result.

**How it fits:** Use [`phase_change_effectiveness`](#phase_change_effectiveness) to check the requested share. Multiply the size by Cmin as [`size_ua`](#size_ua) does to obtain conductance.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.

**Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

**Sources:** how it works: [method section](../methods/flow_inverse.md#phase_change_ntu). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`phase_change_ntu_u`](#phase_change_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at effectiveness = 1 the plain call fails, so this is an error edge and the call gives an error.

**Uncertain form:** [`phase_change_ntu_u`](#phase_change_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at effectiveness = 1 the plain call fails, so the call gives an error and no jump.

### shell_tube_ntu

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**More detail:** The returned NTU is for all casings together. The inverse [shell-and-tube calculation](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger) first finds the required share for one casing, then undoes the one-casing relation. A target at or above the limit of the selected shell count cannot give a finite size.

**How it fits:** Verify with [`shell_tube_effectiveness`](#shell_tube_effectiveness). Use [`shell_tube_max_p`](#shell_tube_max_p) to inspect the related temperature-ratio limit.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`.

**Method:** Undoes the shell combination and then the one-shell relation.

**Sources:** how it works: [method section](../methods/shell_tube.md#shell_tube_ntu). Kind: published. Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly; Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_tube_ntu_u`](#shell_tube_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at effectiveness at the largest value the plain call fails, so this is an error edge and the call gives an error.

**Uncertain form:** [`shell_tube_ntu_u`](#shell_tube_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at effectiveness at the largest value the plain call fails, so the call gives an error and no jump.

### crossflow_unmixed_ntu

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**More detail:** The result is the size whose exact series reaches the requested heat share. A <abbr title="a search that narrows an interval around an input whose calculated output matches the target">[bracketed root search](https://en.wikipedia.org/wiki/Root-finding_algorithms#Bracketing_methods)</abbr> keeps the answer between two trial sizes and narrows that interval. For positive Cr, the target must remain below the forward value at NTU 1000000. Near a limiting share, small changes in the share can cause large size changes.

**How it fits:** The trial values come from [`crossflow_unmixed_effectiveness`](#crossflow_unmixed_effectiveness). Use [`ntu`](#ntu) to select this inverse through an arrangement value.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit.

**Method:** Solves the exact forward series for NTU within its input limit.

**Sources:** how it works: [method section](../methods/crossflow_inverse.md#crossflow_unmixed_ntu). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_unmixed_ntu_u`](#crossflow_unmixed_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `crossflow_unmixed_ntu_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### crossflow_cmax_mixed_ntu

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**More detail:** The returned size applies when the larger-capacity crossing stream mixes. The inverse [effectiveness–NTU relation](https://en.wikipedia.org/wiki/NTU_method) undoes two exponential steps with logarithms. The target must be below the forward relation's limiting share, with limit 1 at zero Cr.

**How it fits:** Use [`crossflow_cmax_mixed_effectiveness`](#crossflow_cmax_mixed_effectiveness) to verify the result. Use [`crossflow_cmin_mixed_ntu`](#crossflow_cmin_mixed_ntu) if the smaller-capacity stream mixes.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`.

**Method:** Uses the inverse Cmax-mixed logarithmic relation.

**Sources:** how it works: [method section](../methods/crossflow_mixed.md#crossflow_cmax_mixed_ntu). Kind: published. Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly; Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_cmax_mixed_ntu_u`](#crossflow_cmax_mixed_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at a >= 1 the plain call fails, so this is an error edge and the call gives an error.

**Uncertain form:** `crossflow_cmax_mixed_ntu_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at a >= 1 the plain call fails, so the call gives an error and no jump.

### crossflow_cmin_mixed_ntu

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**More detail:** The returned size applies when the smaller-capacity crossing stream mixes. The inverse [effectiveness–NTU relation](https://en.wikipedia.org/wiki/NTU_method) undoes the nested exponential terms with logarithms. Extra <abbr title="how many significant digits a number format or calculation retains">precision</abbr> in intermediate steps protects the calculation near the limiting heat share, but the limit itself has no finite size.

**How it fits:** Verify with [`crossflow_cmin_mixed_effectiveness`](#crossflow_cmin_mixed_effectiveness). Use [`size_ua`](#size_ua) to turn a requested duty into conductance.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`.

**Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

**Sources:** how it works: [method section](../methods/crossflow_mixed.md#crossflow_cmin_mixed_ntu). Kind: published. Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly; Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_cmin_mixed_ntu_u`](#crossflow_cmin_mixed_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at b >= 1 the plain call fails, so this is an error edge and the call gives an error.

**Uncertain form:** `crossflow_cmin_mixed_ntu_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at b >= 1 the plain call fails, so the call gives an error and no jump.

### crossflow_both_mixed_ntu

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**More detail:** The result selects the smaller size on the rising part of the heat-share curve. The [bracketed root search](https://en.wikipedia.org/wiki/Root-finding_algorithms#Bracketing_methods) stops below the size at the <abbr title="the largest value in the range being searched">peak</abbr> rather than searching the falling part. For positive Cr the target must be strictly below that peak; zero Cr uses the phase-change inverse.

**How it fits:** Find the upper search boundary with [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak). Verify the returned size with [`crossflow_both_mixed_effectiveness`](#crossflow_both_mixed_effectiveness).

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit.

**Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

**Sources:** how it works: [method section](../methods/crossflow_mixed.md#crossflow_both_mixed_ntu). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_both_mixed_ntu_u`](#crossflow_both_mixed_ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near effectiveness >= peak the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** `crossflow_both_mixed_ntu_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at effectiveness >= peak: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### crossflow_both_mixed_peak

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**More detail:** The pair gives the size at the largest share and that share itself. The calculation finds a zero of the <abbr title="the rate at which a result changes as its input changes">slope</abbr>, using a [bracketed root search](https://en.wikipedia.org/wiki/Root-finding_algorithms#Bracketing_methods), then evaluates the forward relation there. Zero Cr is excluded because the phase-change curve has no finite peak.

**How it fits:** Use this pair to check a target before calling [`crossflow_both_mixed_ntu`](#crossflow_both_mixed_ntu). Use [`crossflow_both_mixed_effectiveness`](#crossflow_both_mixed_effectiveness) to inspect either side of the peak.

**Inputs:**

- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit.

**Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

**Sources:** how it works: [method section](../methods/crossflow_mixed.md#crossflow_both_mixed_peak). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_both_mixed_peak_u`](#crossflow_both_mixed_peak_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near cr = 0 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** [`crossflow_both_mixed_peak_u`](#crossflow_both_mixed_peak_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at cr = 0: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

## Several equal units — shell_tube module

### series_counterflow_effectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**More detail:** The result is the heat share of the whole equal-unit group. The [counterflow series balance](https://en.wikipedia.org/wiki/NTU_method) repeats the same unit temperature relation as the streams pass through the units in opposite order. A separate equal-capacity form avoids a zero denominator, and zero and one are accepted as limits.

**How it fits:** Use [`series_counterflow_unit_effectiveness`](#series_counterflow_unit_effectiveness) to reverse this calculation. Compare with [`series_parallel_effectiveness`](#series_parallel_effectiveness) when the streams pass through units in the other order.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.

**Method:** Uses the counterflow series combination.

**Sources:** how it works: [method section](../methods/shell_tube.md#series_counterflow_effectiveness). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`series_counterflow_effectiveness_u`](#series_counterflow_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near units = 1 (exact), d = 0 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** [`series_counterflow_effectiveness_u`](#series_counterflow_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at units = 1 (exact), d = 0: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### series_counterflow_unit_effectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**More detail:** The result is the required share for one unit of an equal group. The [counterflow series balance](https://en.wikipedia.org/wiki/NTU_method) undoes the same unit temperature relation as the streams pass through the units in opposite order. A separate equal-capacity form avoids a zero denominator, and zero and one are accepted as limits.

**How it fits:** Use [`series_counterflow_effectiveness`](#series_counterflow_effectiveness) to reverse this calculation. Compare with [`series_parallel_effectiveness`](#series_parallel_effectiveness) when the streams pass through units in the other order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.

**Method:** Uses the counterflow series combination in reverse.

**Sources:** how it works: [method section](../methods/shell_tube.md#series_counterflow_unit_effectiveness). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`series_counterflow_unit_effectiveness_u`](#series_counterflow_unit_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`series_counterflow_unit_effectiveness_u`](#series_counterflow_unit_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### series_parallel_effectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**More detail:** The result is the heat share of the whole equal-unit group. The [parallel-flow series balance](https://en.wikipedia.org/wiki/NTU_method) raises to the unit count the fraction of the temperature gap left after heat transfer. It uses logarithms and exponentials to retain small changes, and requires the supplied share below one divided by one plus Cr.

**How it fits:** Use [`series_parallel_unit_effectiveness`](#series_parallel_unit_effectiveness) to reverse this calculation. Compare with [`series_counterflow_effectiveness`](#series_counterflow_effectiveness) when the streams pass through units in the other order.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.

**Method:** Uses the parallel series combination.

**Sources:** how it works: [method section](../methods/shell_tube.md#series_parallel_effectiveness). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`series_parallel_effectiveness_u`](#series_parallel_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at unit_effectiveness >= 1 / s the plain call fails, so this is an error edge and the call gives an error.

**Uncertain form:** [`series_parallel_effectiveness_u`](#series_parallel_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at unit_effectiveness >= 1 / s the plain call fails, so the call gives an error and no jump.

### series_parallel_unit_effectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**More detail:** The result is the required share for one unit of an equal group. The [parallel-flow series balance](https://en.wikipedia.org/wiki/NTU_method) takes the unit-count root of the fraction of the temperature gap left after heat transfer. It uses logarithms and exponentials to retain small changes, and requires the supplied share below one divided by one plus Cr.

**How it fits:** Use [`series_parallel_effectiveness`](#series_parallel_effectiveness) to reverse this calculation. Compare with [`series_counterflow_effectiveness`](#series_counterflow_effectiveness) when the streams pass through units in the other order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.

**Method:** Uses the parallel series combination in reverse.

**Sources:** how it works: [method section](../methods/shell_tube.md#series_parallel_unit_effectiveness). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`series_parallel_unit_effectiveness_u`](#series_parallel_unit_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`series_parallel_unit_effectiveness_u`](#series_parallel_unit_effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

## Temperatures inside a device — flow module

### counterflow_temperatures_at

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

**More detail:** The pair gives local temperatures, not just the two outlets. The [heat balance](https://en.wikipedia.org/wiki/Conservation_of_energy) uses the total duty and an exponential <abbr title="the temperature of each stream along the exchanger">temperature profile</abbr> for unequal capacity rates, with a separate equal-rate form. Position follows the hot stream, so the cold inlet lies at z = 1. Only positions from 0 to 1 are accepted.

**How it fits:** The total duty comes from [`rate`](#rate). Use [`parallel_flow_temperatures_at`](#parallel_flow_temperatures_at) for streams moving in the same direction.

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

**Sources:** how it works: [method section](../methods/flow.md#counterflow_temperatures_at). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`counterflow_temperatures_at_u`](#counterflow_temperatures_at_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`counterflow_temperatures_at_u`](#counterflow_temperatures_at_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### parallel_flow_temperatures_at

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

**More detail:** The pair gives the temperatures at the same position in both streams. The [heat balance](https://en.wikipedia.org/wiki/Conservation_of_energy) uses exponential decay of the difference between the streams. Both inlets lie at z = 0 and both outlets at z = 1, with no accepted positions outside that interval.

**How it fits:** Use [`rate`](#rate) when only the outlets and duty are needed. Compare with [`counterflow_temperatures_at`](#counterflow_temperatures_at) for opposite stream directions.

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

**Sources:** how it works: [method section](../methods/flow.md#parallel_flow_temperatures_at). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`parallel_flow_temperatures_at_u`](#parallel_flow_temperatures_at_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`parallel_flow_temperatures_at_u`](#parallel_flow_temperatures_at_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

## Mean temperature difference — lmtd module

### log_mean_temperature_difference

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**More detail:** The result is the single temperature difference used in a whole-device heat balance. The [logarithmic mean](https://en.wikipedia.org/wiki/Logarithmic_mean) divides the difference between the two end gaps by the logarithm of their ratio. Equal gaps return that same gap, and nearby gaps use a form that avoids loss of accuracy. Both gaps must be positive.

**How it fits:** Use [`counterflow_lmtd`](#counterflow_lmtd) or [`parallel_flow_lmtd`](#parallel_flow_lmtd) to form the gaps from four temperatures.

**Inputs:**

- `dt_a`: K or °C difference; first end difference; finite and greater than 0.
- `dt_b`: same difference unit; second end difference; finite and greater than 0.

**Result:** The log mean temperature difference, in the input difference unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Uses a logarithmic mean with a separate form for equal differences.

**Sources:** how it works: [method section](../methods/lmtd.md#log_mean_temperature_difference). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`log_mean_temperature_difference_u`](#log_mean_temperature_difference_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near dt_a = dt_b (formula changes to dt) the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason); near ratio of the differences the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** [`log_mean_temperature_difference_u`](#log_mean_temperature_difference_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at dt_a = dt_b (formula changes to dt): a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason); seam at ratio of the differences: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### counterflow_lmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**More detail:** The result averages the two gaps that drive heat through an opposite-direction device. The [LMTD method](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) pairs hot inlet with cold outlet and hot outlet with cold inlet. Both gaps must stay positive, even when the cold outlet is warmer than the hot outlet.

**How it fits:** This calls [`log_mean_temperature_difference`](#log_mean_temperature_difference) after pairing the temperatures. Use [`mean_temperature_difference`](#mean_temperature_difference) when another arrangement needs a correction.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0.

**Method:** Pairs temperatures at the same end and computes their logarithmic mean.

**Sources:** how it works: [method section](../methods/lmtd.md#counterflow_lmtd). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`counterflow_lmtd_u`](#counterflow_lmtd_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `counterflow_lmtd_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### parallel_flow_lmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**More detail:** The result averages the gaps at the shared inlet end and shared outlet end. The [LMTD method](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) pairs the two inlets and then the two outlets. A zero or reversed gap is rejected rather than treated as a usable driving difference.

**How it fits:** This uses [`log_mean_temperature_difference`](#log_mean_temperature_difference) for the average. Use [`counterflow_lmtd`](#counterflow_lmtd) when the streams move in opposite directions.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0.

**Method:** Pairs temperatures at the same end and computes their logarithmic mean.

**Sources:** how it works: [method section](../methods/lmtd.md#parallel_flow_lmtd). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`parallel_flow_lmtd_u`](#parallel_flow_lmtd_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `parallel_flow_lmtd_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### p_and_r

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**More detail:** The two ratios describe the end temperatures without retaining their temperature unit. For the [LMTD correction method](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference), P divides the chosen stream change by the inlet gap and R compares the two stream changes. Undefined ratios, P outside [0, 1], and negative R are rejected.

**How it fits:** Pass the pair to [`correction_factor`](#correction_factor) or [`shell_tube_correction_factor`](#shell_tube_correction_factor). Use [`p_and_r_batch`](#p_and_r_batch) for many temperature sets.

**Inputs:**

- `t_in`: °C or K; chosen stream inlet; any finite value.
- `t_out`: same temperature unit; chosen stream outlet; any finite value.
- `t_other_in`: same temperature unit; other stream inlet; any finite value.
- `t_other_out`: same temperature unit; other stream outlet; any finite value.

**Result:** A pair `[p, r]`, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative.

**Method:** Forms P and R from the two stream temperature changes and the inlet difference.

**Sources:** how it works: [method section](../methods/lmtd.md#p_and_r). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`p_and_r_u`](#p_and_r_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`p_and_r_u`](#p_and_r_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### p_and_r_batch

**In plain words:** Runs `p_and_r` for many sets of four temperatures in one call. Each result has the same bits as the single call. A bad set gives its own error and does not stop the others.

**More detail:** The output contains a separate ratio pair or error for each input position. This batched [LMTD preparation](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) applies the same <abbr title="a call handling one set of inputs">scalar</abbr> temperature-ratio calculation in chunks of at most 64 sets. It checks all <abbr title="a view of a sequence of values">slice</abbr> lengths before writing, so a length mismatch leaves the output untouched.

**How it fits:** Use [`p_and_r`](#p_and_r) for one set. Each successful pair can feed [`correction_factor`](#correction_factor).

**Inputs:**

- `t_in`, `t_out`, `t_other_in`, `t_other_out`: slices of temperatures, as for `p_and_r`; all must have the same length.
- `out`: a slice of results with that same length.

**Result:** Fills `out` with one `[p, r]` pair or one error for each set. A wrong slice length gives a length error and writes nothing.

**It fails when:** A slice length differs from the others. A bad set of values gives the error of `p_and_r` in its own place.

**Method:** Runs the single call for each set, in chunks of at most 64 sets. Batch functions are in the Rust library only.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### mean_temperature_difference

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**More detail:** The result is the effective temperature gap for the chosen arrangement. The [LMTD method](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) multiplies the counterflow mean by F computed from the cold-stream P and R. Both counterflow end gaps must be positive, and this <abbr title="a function that selects another calculation from an arrangement value">dispatcher</abbr> excludes both-<abbr title="able to mix across the stream width">mixed</abbr> crossflow.

**How it fits:** It joins [`p_and_r`](#p_and_r), [`counterflow_lmtd`](#counterflow_lmtd) and [`correction_factor`](#correction_factor). Use [`ua_from_temperatures`](#ua_from_temperatures) to divide a known duty by this gap.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** The corrected mean temperature difference in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.

**Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

**Sources:** how it works: [method section](../methods/lmtd.md#mean_temperature_difference). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`mean_temperature_difference_u`](#mean_temperature_difference_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`mean_temperature_difference_u`](#mean_temperature_difference_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### ua_from_temperatures

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**More detail:** The result is the whole-device conductance implied by the measured temperatures and duty. The [LMTD sizing method](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) divides duty by the corrected mean gap. The temperature-gap and arrangement limits of that correction still apply, including the exclusion of both-mixed crossflow.

**How it fits:** This uses [`mean_temperature_difference`](#mean_temperature_difference). Use [`size_ua`](#size_ua) instead when the inlets and requested duty are known but the outlets are not.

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

**Sources:** how it works: [method section](../methods/lmtd.md#ua_from_temperatures). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`ua_from_temperatures_u`](#ua_from_temperatures_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`ua_from_temperatures_u`](#ua_from_temperatures_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

## Correct the temperature difference — correction module

### shell_tube_correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**More detail:** The result scales counterflow LMTD to the gap available in the shell arrangement. The [shell-and-tube LMTD calculation](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger) reduces the whole-device P to a one-shell value and evaluates a logarithmic relation. Zero P or zero R gives the limiting factor 1; other targets must lie below the shell limit.

**How it fits:** Form P and R with [`p_and_r`](#p_and_r). Check the limit with [`shell_tube_max_p`](#shell_tube_max_p).

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit.

**Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

**Sources:** how it works: [method section](../methods/correction.md#shell_tube_correction_factor). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_tube_correction_factor_u`](#shell_tube_correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at p at the largest p the plain call fails, so this is an error edge and the call gives an error.

**Uncertain form:** [`shell_tube_correction_factor_u`](#shell_tube_correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: at p at the largest p the plain call fails, so the call gives an error and no jump.

### shell_tube_max_p

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**More detail:** The result is a limiting temperature ratio, not a finite-size design target. The [shell-and-tube calculation](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger) finds the one-shell limit and combines the selected number of equal shells. At positive R a usable correction factor requires a smaller P.

**How it fits:** Use the limit before calling [`shell_tube_correction_factor`](#shell_tube_correction_factor). Use [`shell_tube_ntu`](#shell_tube_ntu) when the target is expressed as effectiveness.

**Inputs:**

- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** The limiting P, with no unit; use a smaller P when R is positive.

**It fails when:** An input is outside its allowed range, or the result is not finite.

**Method:** Finds the one-shell limit and combines the equal shells.

**Sources:** how it works: [method section](../methods/correction.md#shell_tube_max_p). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_tube_max_p_u`](#shell_tube_max_p_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near r = 0 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** [`shell_tube_max_p_u`](#shell_tube_max_p_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at r = 0: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**More detail:** The result adjusts counterflow LMTD for the selected flow pattern. The [LMTD method](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) uses the shell formula for shell-and-tube, or divides counterflow NTU by the selected arrangement NTU for the other supported patterns. Counterflow returns 1 for valid inputs; both-mixed crossflow is excluded from this dispatcher.

**How it fits:** Get P and R from [`p_and_r`](#p_and_r). For both-mixed crossflow, call [`crossflow_both_mixed_correction_factor`](#crossflow_both_mixed_correction_factor) directly.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit.

**Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

**Sources:** how it works: [method section](../methods/correction.md#correction_factor). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`correction_factor_u`](#correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near p = 0 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** [`correction_factor_u`](#correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at p = 0: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### crossflow_both_mixed_correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

**More detail:** The result adjusts counterflow LMTD using the smaller-size solution for both-mixed crossflow. The [LMTD method](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) divides counterflow NTU by the rising-branch both-mixed NTU for the same heat share and Cr. At R above 1 it uses heat share P times R and Cr equal to one divided by R. A target at the peak is also rejected by the inverse, while zero P returns 1.

**How it fits:** Use [`p_and_r`](#p_and_r) to obtain the temperature ratios. The denominator comes from [`crossflow_both_mixed_ntu`](#crossflow_both_mixed_ntu).

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit.

**It fails when:** `p` or `r` is outside its range (`InvalidInput`), or the requested heat share is at or above 1 or above the peak of this arrangement (`NoValue`). P = 0 gives 1.

**Example:** `crossflow_both_mixed_correction_factor(0.3_f64, 0.5)` gives a value in (0, 1].

**Method:** The ratio of the counterflow NTU to the rising-branch both-mixed NTU at the same heat share and capacity ratio.

**Sources:** how it works: [method section](../methods/crossflow_both_mixed_f.md#crossflow_both_mixed_correction_factor). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`crossflow_both_mixed_correction_factor_u`](#crossflow_both_mixed_correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`crossflow_both_mixed_correction_factor_u`](#crossflow_both_mixed_correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

## Select a device and find duty or size — rating module

### effectiveness

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**More detail:** The returned share has the same meaning for every arrangement. This [effectiveness–NTU dispatcher](https://en.wikipedia.org/wiki/NTU_method) selects the corresponding forward relation from the arrangement value. It inherits that relation's limits, including the both-<abbr title="kept in separate channels across the stream width">unmixed</abbr> cap of NTU 1000000.

**How it fits:** Use [`rate`](#rate) to turn the share into duty and outlet temperatures. Use [`ntu`](#ntu) for the supported inverse choices.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000.

**Method:** Calls the effectiveness function for the selected arrangement.

**Sources:** how it works: [method section](../methods/rating.md#effectiveness). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`effectiveness_u`](#effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`effectiveness_u`](#effectiveness_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### rate

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

**More detail:** The result contains duty and the two outlet temperatures for the known device. The [heat balance](https://en.wikipedia.org/wiki/Conservation_of_energy) multiplies effectiveness by Cmin and the inlet temperature difference, then divides duty by each capacity rate to find each stream's temperature change. The derived NTU must be finite and meet the selected arrangement's limits.

**How it fits:** This calls [`effectiveness`](#effectiveness) after deriving NTU and Cr. Use [`size_ua`](#size_ua) to choose conductance from a required duty.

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

**Sources:** how it works: [method section](../methods/rating.md#rate). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`rate_u`](#rate_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`rate_u`](#rate_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### ntu

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

**More detail:** The result is the size measure for the selected arrangement and heat share. The inverse [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method) delegates to that arrangement's inverse and inherits its attainable-share limits. Both-mixed crossflow is rejected because choosing between its two possible sizes requires a separate call.

**How it fits:** Use [`effectiveness`](#effectiveness) to check the result. For the smaller both-mixed solution, call [`crossflow_both_mixed_ntu`](#crossflow_both_mixed_ntu).

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit.

**Method:** Calls the inverse function for the selected arrangement.

**Sources:** how it works: [method section](../methods/rating.md#ntu). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`ntu_u`](#ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`ntu_u`](#ntu_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### size_ua

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

**More detail:** The result is conductance rather than the unitless size NTU. The inverse [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method) divides the requested duty by the largest possible duty, finds NTU, and multiplies it by Cmin. Equal inlet temperatures permit only zero duty, which gives zero conductance. Other cases inherit the inverse limits and exclude both-mixed crossflow.

**How it fits:** This uses [`ntu`](#ntu) for the inverse step. Use [`rate`](#rate) with the returned conductance to compute the outlet temperatures.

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

**Sources:** how it works: [method section](../methods/rating.md#size_ua). Kind: definition. no outside source. Status: complete.

**Uncertain form:** [`size_ua_u`](#size_ua_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`size_ua_u`](#size_ua_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

## Number operations — Float trait

<abbr title="the Rust number interface implemented here only by f32 and f64">Float</abbr> is the Rust trait used by these calculations.
A trait supplies a shared set of operations for different number types.
Here the types are <abbr title="the 32-bit floating-point format">f32</abbr> and f64.
The math package <abbr title="the math package used here for square roots, exponentials and logarithms">libm</abbr> evaluates the <abbr title="a mathematical function such as an exponential or logarithm, evaluated here through libm">transcendental</abbr> operations, such as exponentials and logarithms.

### from_f64

**In plain words:** Converts a number to the number type used by your calculation. Use it to supply a constant to code that accepts either float type.

**More detail:** The result represents the supplied number in the selected Float format. [Floating-point rounding](https://en.wikipedia.org/wiki/IEEE_754#Rounding_rules) chooses the nearest representable value and resolves halfway cases toward an even last <abbr title="one binary digit">bit</abbr>. Conversion to f32 may lose precision or <abbr title="a magnitude too large for the finite number format">overflow</abbr> to <abbr title="a special floating-point value beyond finite magnitudes">infinity</abbr>; the operation returns no library error.

**How it fits:** Use [`to_f64`](#to_f64) to widen a value for inspection. Use [`is_finite`](#is_finite) when overflow must be detected.

**Inputs:**

- `v`: any f64 value; units follow the quantity.

**Result:** The nearest value in the target type; a value too large for f32 becomes infinity.

**It fails when:** It returns no Error; NaN stays NaN.

**Method:** Rounds to the target format with ties to even.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### to_f64

**In plain words:** Converts your number to the wider number format. Use it when you need an f64 value.

**More detail:** The result is the same numerical value represented as f64. This [floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) is exact for every finite f32 value and leaves f64 unchanged. Widening does not recover digits lost in an earlier calculation.

**How it fits:** Use [`from_f64`](#from_f64) to convert back to the selected format. Use [`is_nan`](#is_nan) when an undefined value must be detected.

**Inputs:**

- `self`: any Float value; units follow the quantity.

**Result:** The value as f64, with no rounding loss.

**It fails when:** It returns no Error.

**Method:** Converts f32 exactly or keeps f64 unchanged.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### abs

**In plain words:** Removes the minus sign from a number. Use it to compare the size of a temperature difference or an error.

**More detail:** The result is the magnitude of the input with a nonnegative sign. The [absolute-value operation](https://en.wikipedia.org/wiki/Absolute_value) clears the <abbr title="the binary digit recording whether a number has a negative sign">sign bit</abbr> without <abbr title="replacing a number by a nearby value the format can store">rounding</abbr> the magnitude. Negative zero becomes positive zero, while infinity and <abbr title="not a number: the special value for an undefined numerical result">NaN</abbr> remain special values.

**How it fits:** This supports distance and error comparisons throughout the calculations. Pair it with [`max`](#max) to compare magnitudes on a common scale.

**Inputs:**

- `self`: any Float value; units follow the quantity.

**Result:** The magnitude in the same unit.

**It fails when:** It returns no Error; NaN remains NaN.

**Method:** Clears the sign bit.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### min

**In plain words:** Selects the smaller of two numbers. Use it to choose the smaller heat capacity rate.

**More detail:** The result is the first input only when it compares strictly less than the second. This [minimum operation](https://en.wikipedia.org/wiki/Maximum_and_minimum) otherwise returns the second input, including ties and comparisons involving NaN. It therefore does not promise to ignore NaN in both input positions.

**How it fits:** Use [`max`](#max) to select the larger value. Check with [`is_nan`](#is_nan) first if either input may be undefined.

**Inputs:**

- `self`: any Float value.
- `other`: any Float value in the same unit.

**Result:** The smaller value, or `other` when the comparison is false, including a NaN input.

**It fails when:** It returns no Error.

**Method:** Compares self with other and selects a value.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### max

**In plain words:** Selects the larger of two numbers. Use it to choose the larger heat capacity rate.

**More detail:** The result is the first input only when it compares strictly greater than the second. This [maximum operation](https://en.wikipedia.org/wiki/Maximum_and_minimum) otherwise returns the second input, including ties and comparisons involving NaN. Swapping inputs can therefore change which special value is returned.

**How it fits:** Use [`min`](#min) for the smaller value. Use [`is_finite`](#is_finite) when only ordinary finite inputs are allowed.

**Inputs:**

- `self`: any Float value.
- `other`: any Float value in the same unit.

**Result:** The larger value, or `other` when the comparison is false, including a NaN input.

**It fails when:** It returns no Error.

**Method:** Compares self with other and selects a value.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### sqrt

**In plain words:** Finds the number whose square gives your input. Use it when a relation needs a square root.

**More detail:** The result is the nonnegative number whose square is the input. The [square-root operation](https://en.wikipedia.org/wiki/Square_root) is evaluated by libm in the selected number format. Negative finite inputs produce NaN rather than a library Error.

**How it fits:** This supports the one-shell relation in [`shell_tube_effectiveness`](#shell_tube_effectiveness). Use [`is_nan`](#is_nan) to detect an undefined result in direct number work.

**Inputs:**

- `self`: any Float value; a real square root needs a nonnegative value.

**Result:** The square root; its unit is the square root of the input unit.

**It fails when:** It returns no Error; a negative input gives NaN.

**Method:** Calls the libm square-root operation.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### exp

**In plain words:** Finds the natural exponential of your number. Use it for changes that depend on the current temperature difference.

**More detail:** The result is e raised to the input value. The [exponential function](https://en.wikipedia.org/wiki/Exponential_function) is evaluated by libm in the selected number format. Very large positive inputs may overflow to infinity, and very negative inputs may round to zero.

**How it fits:** Use [`exp_m1`](#exp_m1) when the next step would subtract one. Use [`ln`](#ln) for the inverse operation on positive values.

**Inputs:**

- `self`: any Float value, with no unit.

**Result:** The exponential, with no unit.

**It fails when:** It returns no Error; overflow gives infinity and NaN gives NaN.

**Method:** Calls the libm exponential operation.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### exp_m1

**In plain words:** Finds the natural exponential less one. Use it when the input is small and subtracting one would lose accuracy.

**More detail:** The result is the exponential of the input minus one. This [exponential evaluation](https://en.wikipedia.org/wiki/Exponential_function) uses libm's dedicated operation to avoid <abbr title="loss of useful digits when nearly equal computed numbers are subtracted">cancellation</abbr> for inputs near zero. It retains small changes that can disappear if an exponential is rounded to one before subtraction.

**How it fits:** This is the stable building block for [`phase_change_effectiveness`](#phase_change_effectiveness). Use [`exp`](#exp) when no subtraction of one is needed.

**Inputs:**

- `self`: any Float value, with no unit.

**Result:** The exponential less one, with no unit.

**It fails when:** It returns no Error; overflow gives infinity and NaN gives NaN.

**Method:** Calls the libm expm1 operation.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### ln

**In plain words:** Finds the natural logarithm of a number. Use it to undo a natural exponential.

**More detail:** The result is the exponent to which e must be raised to obtain the input. The [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) is evaluated by libm in the selected format. Zero gives negative infinity and negative finite inputs give NaN rather than library errors.

**How it fits:** Use [`exp`](#exp) for the inverse operation. Use [`ln_1p`](#ln_1p) for the logarithm of one plus a small value.

**Inputs:**

- `self`: any Float value, with no unit; a finite real result needs a value greater than 0.

**Result:** The natural logarithm, with no unit.

**It fails when:** It returns no Error; zero gives negative infinity and a negative input gives NaN.

**Method:** Calls the libm logarithm operation.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### ln_1p

**In plain words:** Finds the natural logarithm after adding one to your number. Use it for small changes where adding one first would lose accuracy.

**More detail:** The result is the natural logarithm of one plus the input. The dedicated [logarithm evaluation](https://en.wikipedia.org/wiki/Natural_logarithm) avoids losing a small input when adding it to one. An input of negative one gives negative infinity, and a smaller input gives NaN.

**How it fits:** This supplies the stable inverse calculation in [`phase_change_ntu`](#phase_change_ntu). Use [`ln`](#ln) when the input is already the full positive argument.

**Inputs:**

- `self`: any Float value, with no unit; a finite real result needs a value greater than -1.

**Result:** The natural logarithm of one plus the input, with no unit.

**It fails when:** It returns no Error; -1 gives negative infinity and an input below -1 gives NaN.

**Method:** Calls the libm log1p operation.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### is_nan

**In plain words:** Checks whether a number marks an undefined result. Use it before using a result from a direct number operation.

**More detail:** The result is true only for the special not-a-number value. The [NaN check](https://en.wikipedia.org/wiki/NaN) uses the number format rather than an approximate numerical comparison. Infinity is not NaN, so false does not imply a finite value.

**How it fits:** Use [`is_finite`](#is_finite) when both infinity and NaN must be rejected. Check results from [`sqrt`](#sqrt) when a negative input is possible.

**Inputs:**

- `self`: any Float value; any unit.

**Result:** True for NaN and false otherwise, with no unit.

**It fails when:** It returns no Error.

**Method:** Uses the number format NaN check.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

### is_finite

**In plain words:** Checks whether a number can be used as a finite input. Use it to reject infinity and undefined results.

**More detail:** The result says whether the input is neither infinity nor NaN. The [floating-point classification](https://en.wikipedia.org/wiki/IEEE_754#Formats) accepts zero and every finite representable magnitude. It checks the value category without changing or rounding the number.

**How it fits:** Use this after [`exp`](#exp) if overflow is possible. Use [`is_nan`](#is_nan) to distinguish NaN from infinity.

**Inputs:**

- `self`: any Float value; any unit.

**Result:** True when the number is neither infinity nor NaN, with no unit.

**It fails when:** It returns no Error.

**Method:** Uses the number format finite-value check.

**Uncertain form:** none. This function takes plain numbers only.

**Uncertain form:** none. This function takes plain numbers only.

## Shell patterns — shell_f_h and shell_j_x modules

The <abbr title="Tubular Exchanger Manufacturers Association; its shell letters identify flow paths">TEMA</abbr> shell letters name the modeled flow paths.
The shell-side convention uses Cs for the shell capacity rate and Ct for the tube capacity rate.
Here ntu1 = UA / Cs and r = Cs / Ct; r may exceed 1.
The F shell pattern differs from the correction factor also named F.

### shell_f_p

**Availability:** Rust only.

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**More detail:** The result is the shell stream's temperature-change share P. The ideal [shell-and-tube model](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger) reduces this F shell with two tube passes to counterflow. Here ntu1 uses the shell capacity rate and r may exceed 1; no heat crosses the separating <abbr title="a partition that guides fluid inside a shell">baffle</abbr> in the model.

**How it fits:** Use [`shell_f_ntu1`](#shell_f_ntu1) for the inverse. Use [`shell_f_correction_factor`](#shell_f_correction_factor) for the LMTD route.

**Inputs:**

- `ntu1`: no unit; UA / Cs, shell-side heat capacity rate; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0 (may exceed 1).

**Result:** P, no unit, in [0, min(1, 1/r)].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow relation at ntu1 and r.

**Sources:** how it works: [method section](../methods/shell_f_h.md#shell_f_p). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_f_p_u`](#shell_f_p_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near x < 1e-8 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason); near r <= 1 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** `shell_f_p_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at x < 1e-8: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason); seam at r <= 1: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### shell_f_ntu1

**Availability:** Rust only.

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**More detail:** The result is UA divided by the shell capacity rate. The inverse [counterflow relation](https://en.wikipedia.org/wiki/NTU_method) uses a logarithm and a separate form at r = 1. A finite answer requires both P and P times r below 1.

**How it fits:** Use [`shell_f_p`](#shell_f_p) to verify the result. The equivalent mean-gap correction is [`shell_f_correction_factor`](#shell_f_correction_factor).

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Inverse counterflow relation.

**Sources:** how it works: [method section](../methods/shell_f_h.md#shell_f_ntu1). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_f_ntu1_u`](#shell_f_ntu1_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `shell_f_ntu1_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### shell_f_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**More detail:** The returned factor is 1 for inputs that pass the range checks. In the ideal [shell-and-tube model](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger), this two-pass F shell has the same temperature relation as counterflow. The code still rejects a temperature share that needs an unbounded size.

**How it fits:** Use [`shell_f_p`](#shell_f_p) to predict P from a known size. Use [`shell_f_ntu1`](#shell_f_ntu1) to size from P.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit; always 1.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Checks the range, then returns 1.

**Sources:** how it works: [method section](../methods/shell_f_h.md#shell_f_correction_factor). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_f_correction_factor_u`](#shell_f_correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `shell_f_correction_factor_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### shell_j_p

**Availability:** Rust only.

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**More detail:** The result averages the temperature changes of the two shell halves. The divided-flow [shell-and-tube model](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger) combines a counterflow half and a parallel-flow half, each with capacity ratio r divided by two. It assumes a middle shell inlet, one tube pass and equal shell-flow splitting; r may exceed 1.

**How it fits:** Use [`shell_j_ntu1`](#shell_j_ntu1) to size this arrangement. Use [`shell_j2_p`](#shell_j2_p) for the two-tube-pass model.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow half and parallel-flow half, each at ntu1 and r/2; shell outlets mixed.

**Sources:** how it works: [method section](../methods/shell_j_x.md#shell_j_p). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_j_p_u`](#shell_j_p_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near r < 2 the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason); at p >= j_pmax(r) the plain call fails, so this is an error edge and the call gives an error.

**Uncertain form:** `shell_j_p_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at r < 2: a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason); at p >= j_pmax(r) the plain call fails, so the call gives an error and no jump.

### shell_j_ntu1

**Availability:** Rust only.

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**More detail:** The result is the size based on the shell capacity rate. A [bracketed root search](https://en.wikipedia.org/wiki/Root-finding_algorithms#Bracketing_methods) enlarges a trial interval and then narrows it around the requested P. The target must be below 2 divided by (2 + r) for r at most 2, or below one divided by r above 2.

**How it fits:** Trial values come from [`shell_j_p`](#shell_j_p). Use [`shell_j_correction_factor`](#shell_j_correction_factor) when working from LMTD.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Bracketed root search on the increasing relation of shell_j_p.

**Sources:** how it works: [method section](../methods/shell_j_x.md#shell_j_ntu1). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: gap: derivation not yet written in the section; no source read (read: none).

**Uncertain form:** [`shell_j_ntu1_u`](#shell_j_ntu1_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `shell_j_ntu1_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### shell_j_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**More detail:** The result is the fraction of counterflow LMTD available in the one-tube-pass J shell. The [LMTD calculation](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) divides the counterflow shell-based size by the J-shell size at the same P and r. Zero P returns the limiting factor 1; other inputs must have a finite inverse.

**How it fits:** This uses [`shell_j_ntu1`](#shell_j_ntu1). Use [`shell_j2_correction_factor`](#shell_j2_correction_factor) for two tube passes.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow ntu1 divided by the J ntu1.

**Sources:** how it works: [method section](../methods/shell_j_x.md#shell_j_correction_factor). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: gap: derivation not yet written in the section; no source read (read: none).

**Uncertain form:** [`shell_j_correction_factor_u`](#shell_j_correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `shell_j_correction_factor_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### shell_j2_p

**Availability:** Rust only.

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**More detail:** The result is the shell stream's temperature-change share for two tube passes. The <abbr title="The exponential operation extended to a matrix, used to solve linked temperature balances.">[matrix exponential method](https://en.wikipedia.org/wiki/Matrix_exponential)</abbr> solves the linked heat balances of the two shell halves and both tube passes using a 3 by 3 matrix. The method accounts for their shared temperatures rather than averaging independent one-pass exchangers. The accepted range is ntu1 at most 50 and ntu1 times (1 + r) at most 60. The share can reach a peak within this model.

**How it fits:** Use [`shell_j2_ntu1`](#shell_j2_ntu1) to find the smaller size on the <abbr title="the part of a curve where the result increases as the input increases">rising branch</abbr>. Compare with [`shell_j_p`](#shell_j_p) for one tube pass.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, in [0, 50], with ntu1 (1 + r) at most 60.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. P rises with ntu1 to a peak, then falls.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Coupled balances of both shell halves and both tube passes, solved with a 3 by 3 matrix exponential.

**Sources:** how it works: [method section](../methods/shell_j_x.md#shell_j2_p). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: gap: derivation not yet written in the section; no source read (read: none).

**Uncertain form:** [`shell_j2_p_u`](#shell_j2_p_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: near ntu1 > 50 (table limit, pending) the formula changes: a small step in the value is a corner (the larger std_dev is given with the near_limit warning) and a large step is a jump (that output is unavailable, with the reason).

**Uncertain form:** `shell_j2_p_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. Corners and jumps: seam at ntu1 > 50 (table limit, pending): a small step in the value is a corner (the result has the larger std_dev and the near_limit warning), a large step is a jump (that output is unavailable, with the reason).

### shell_j2_ntu1

**Availability:** Rust only.

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**More detail:** The result selects the smaller size that reaches P before the peak. A <abbr title="a search that narrows an interval around a peak or a minimum using two interior trial points">[golden-section search](https://en.wikipedia.org/wiki/Golden-section_search)</abbr> first locates the peak, then a bracketed root search solves on the rising branch. The search stays within ntu1 at most 50 and ntu1 times (1 + r) at most 60. A target at or above the largest P found within that range is rejected.

**How it fits:** The forward model is [`shell_j2_p`](#shell_j2_p). Use [`shell_j2_correction_factor`](#shell_j2_correction_factor) to obtain the associated LMTD adjustment.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Golden-section search for the peak of shell_j2_p, then a bracketed root search below it.

**Sources:** how it works: [method section](../methods/shell_j_x.md#shell_j2_ntu1). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: gap: derivation not yet written in the section; no source read (read: none).

**Uncertain form:** [`shell_j2_ntu1_u`](#shell_j2_ntu1_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `shell_j2_ntu1_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### shell_j2_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**More detail:** The result uses the rising-branch size of the two-tube-pass J shell. The [LMTD calculation](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) divides the counterflow size by that J-shell size at the same P and r. Zero P returns 1, while other targets must satisfy the inverse's peak and size limits.

**How it fits:** This relies on [`shell_j2_ntu1`](#shell_j2_ntu1). Use [`shell_j_correction_factor`](#shell_j_correction_factor) for one tube pass.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow ntu1 divided by the J two-pass ntu1.

**Sources:** how it works: [method section](../methods/shell_j_x.md#shell_j2_correction_factor). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: gap: derivation not yet written in the section; no source read (read: none).

**Uncertain form:** [`shell_j2_correction_factor_u`](#shell_j2_correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** [`shell_j2_correction_factor_u`](#shell_j2_correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### shell_x_p

**Availability:** Rust only.

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**More detail:** The result is the shell stream's temperature-change share in an unmixed crossflow model. The [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method) uses the exact both-unmixed series directly for r at most 1. Above 1 it uses NTU equal to ntu1 times r and Cr equal to one divided by r, then divides the share by r. The transformed NTU must meet the series limit of 1000000.

**How it fits:** This uses [`crossflow_unmixed_effectiveness`](#crossflow_unmixed_effectiveness). Use [`shell_x_ntu1`](#shell_x_ntu1) for sizing in the shell-based convention.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** crossflow_unmixed_effectiveness at (ntu1, r) for r <= 1; at (ntu1 r, 1/r) divided by r above.

**Sources:** how it works: [method section](../methods/shell_j_x.md#shell_x_p). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_x_p_u`](#shell_x_p_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `shell_x_p_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### shell_x_ntu1

**Availability:** Rust only.

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**More detail:** The result is conductance divided by the shell capacity rate. The inverse [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method) converts P and r to the Cmin convention, solves the exact unmixed model, and converts size back. It inherits the series size cap and the corresponding attainable-share limit.

**How it fits:** This wraps [`crossflow_unmixed_ntu`](#crossflow_unmixed_ntu). Verify the shell-based result with [`shell_x_p`](#shell_x_p).

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** crossflow_unmixed_ntu with the same conversion.

**Sources:** how it works: [method section](../methods/shell_j_x.md#shell_x_ntu1). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_x_ntu1_u`](#shell_x_ntu1_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `shell_x_ntu1_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

### shell_x_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA X shell.

**More detail:** The result adjusts counterflow LMTD for the unmixed X-shell model. The [LMTD calculation](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference) divides counterflow ntu1 by X-shell ntu1 for the same P and r. Zero P returns 1; other inputs must admit a finite X-shell inverse within the series limit.

**How it fits:** This uses [`shell_x_ntu1`](#shell_x_ntu1). Use [`shell_x_p`](#shell_x_p) to predict the shell temperature ratio from size.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow ntu1 divided by the X ntu1.

**Sources:** how it works: [method section](../methods/shell_j_x.md#shell_x_correction_factor). Kind: derived. Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate. Status: complete.

**Uncertain form:** [`shell_x_correction_factor_u`](#shell_x_correction_factor_u) takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limit: a warning near_limit that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

**Uncertain form:** `shell_x_correction_factor_u` takes one measured number (value, std_dev) for each real input, in the same order, and gives the same value with its std_dev. Limits: a near_limit warning that names the input shows when an input is within 2 std_dev of its range limit. This function has no seam, so it has no corner and no jump.

## Uncertain calls — the plain call and the call with uncertainty

Each function above has an uncertain form. Plain calls do not change.
The uncertain form takes a value and a standard deviation for each real input.
It returns the value of the plain call, a standard deviation, the gradient and any warnings.
A `near_limit` warning means that an input is near a corner or an input limit.

| Plain call | Uncertain call |
|---|---|
| `counterflow_effectiveness(ntu, cr)` returns a number. | `counterflow_effectiveness_u(...)` returns the same number, a standard deviation, the gradient and warnings. |
| `phase_change_ntu(effectiveness)` returns a number. | `phase_change_ntu_u(...)` returns the same number, a standard deviation, the gradient and warnings. |

### phase_change_ntu_u

**In plain words:** Same as `phase_change_ntu`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`phase_change_ntu`](#phase_change_ntu) for the plain call. Use [`phase_change_ntu_propagate`](#phase_change_ntu_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_ntu`, in the same order.

**Result:** The size needed when one stream stays at a fixed temperature, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### phase_change_ntu_propagate

**In plain words:** Same as `phase_change_ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`phase_change_ntu_u`](#phase_change_ntu_u) for one measured number for each input. Use [`phase_change_ntu`](#phase_change_ntu) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `phase_change_ntu_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_tube_max_p_u

**In plain words:** Same as `shell_tube_max_p`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`shell_tube_max_p`](#shell_tube_max_p) for the plain call. Use [`shell_tube_max_p_propagate`](#shell_tube_max_p_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_max_p`, in the same order.

**Result:** The largest heat share a shell-and-tube device can reach, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_tube_max_p_propagate

**In plain words:** Same as `shell_tube_max_p_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`shell_tube_max_p_u`](#shell_tube_max_p_u) for one measured number for each input. Use [`shell_tube_max_p`](#shell_tube_max_p) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_max_p_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_tube_correction_factor_u

**In plain words:** Same as `shell_tube_correction_factor`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`shell_tube_correction_factor`](#shell_tube_correction_factor) for the plain call. Use [`shell_tube_correction_factor_propagate`](#shell_tube_correction_factor_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for a shell-and-tube device, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_tube_correction_factor_propagate

**In plain words:** Same as `shell_tube_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`shell_tube_correction_factor_u`](#shell_tube_correction_factor_u) for one measured number for each input. Use [`shell_tube_correction_factor`](#shell_tube_correction_factor) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### log_mean_temperature_difference_u

**In plain words:** Same as `log_mean_temperature_difference`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`log_mean_temperature_difference`](#log_mean_temperature_difference) for the plain call. Use [`log_mean_temperature_difference_propagate`](#log_mean_temperature_difference_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `log_mean_temperature_difference`, in the same order.

**Result:** The log mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### log_mean_temperature_difference_propagate

**In plain words:** Same as `log_mean_temperature_difference_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`log_mean_temperature_difference_u`](#log_mean_temperature_difference_u) for one measured number for each input. Use [`log_mean_temperature_difference`](#log_mean_temperature_difference) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `log_mean_temperature_difference_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### mean_temperature_difference_u

**In plain words:** Same as `mean_temperature_difference`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`mean_temperature_difference`](#mean_temperature_difference) for the plain call. Use [`mean_temperature_difference_propagate`](#mean_temperature_difference_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `mean_temperature_difference`, in the same order.

**Result:** The mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### mean_temperature_difference_propagate

**In plain words:** Same as `mean_temperature_difference_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`mean_temperature_difference_u`](#mean_temperature_difference_u) for one measured number for each input. Use [`mean_temperature_difference`](#mean_temperature_difference) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `mean_temperature_difference_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### p_and_r_u

**In plain words:** Same as `p_and_r`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`p_and_r`](#p_and_r) for the plain call. Use [`p_and_r_propagate`](#p_and_r_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `p_and_r`, in the same order.

**Result:** P and R, each with its std_dev; an output is unavailable, with a reason, where its slope has no single value.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### p_and_r_propagate

**In plain words:** Same as `p_and_r_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`p_and_r_u`](#p_and_r_u) for one measured number for each input. Use [`p_and_r`](#p_and_r) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `p_and_r_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### ua_from_temperatures_u

**In plain words:** Same as `ua_from_temperatures`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`ua_from_temperatures`](#ua_from_temperatures) for the plain call. Use [`ua_from_temperatures_propagate`](#ua_from_temperatures_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `ua_from_temperatures`, in the same order.

**Result:** The UA value, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### ua_from_temperatures_propagate

**In plain words:** Same as `ua_from_temperatures_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`ua_from_temperatures_u`](#ua_from_temperatures_u) for one measured number for each input. Use [`ua_from_temperatures`](#ua_from_temperatures) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `ua_from_temperatures_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### crossflow_both_mixed_correction_factor_u

**In plain words:** Same as `crossflow_both_mixed_correction_factor`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`crossflow_both_mixed_correction_factor`](#crossflow_both_mixed_correction_factor) for the plain call. Use [`crossflow_both_mixed_correction_factor_propagate`](#crossflow_both_mixed_correction_factor_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `crossflow_both_mixed_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for crossflow with both streams mixed, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### crossflow_both_mixed_correction_factor_propagate

**In plain words:** Same as `crossflow_both_mixed_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`crossflow_both_mixed_correction_factor_u`](#crossflow_both_mixed_correction_factor_u) for one measured number for each input. Use [`crossflow_both_mixed_correction_factor`](#crossflow_both_mixed_correction_factor) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `crossflow_both_mixed_correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_j2_correction_factor_u

**In plain words:** Same as `shell_j2_correction_factor`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`shell_j2_correction_factor`](#shell_j2_correction_factor) for the plain call. Use [`shell_j2_correction_factor_propagate`](#shell_j2_correction_factor_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_j2_correction_factor`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The correction of the temperature difference for the TEMA J shell with two shell-side passes, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_j2_correction_factor_propagate

**In plain words:** Same as `shell_j2_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`shell_j2_correction_factor_u`](#shell_j2_correction_factor_u) for one measured number for each input. Use [`shell_j2_correction_factor`](#shell_j2_correction_factor) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_j2_correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_tube_effectiveness_u

**In plain words:** Same as `shell_tube_effectiveness`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`shell_tube_effectiveness`](#shell_tube_effectiveness) for the plain call. Use [`shell_tube_effectiveness_propagate`](#shell_tube_effectiveness_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of a shell-and-tube exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_tube_effectiveness_propagate

**In plain words:** Same as `shell_tube_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`shell_tube_effectiveness_u`](#shell_tube_effectiveness_u) for one measured number for each input. Use [`shell_tube_effectiveness`](#shell_tube_effectiveness) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_tube_ntu_u

**In plain words:** Same as `shell_tube_ntu`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`shell_tube_ntu`](#shell_tube_ntu) for the plain call. Use [`shell_tube_ntu_propagate`](#shell_tube_ntu_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_ntu`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The number of transfer units of a shell-and-tube exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_tube_ntu_propagate

**In plain words:** Same as `shell_tube_ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`shell_tube_ntu_u`](#shell_tube_ntu_u) for one measured number for each input. Use [`shell_tube_ntu`](#shell_tube_ntu) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_ntu_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### series_counterflow_effectiveness_u

**In plain words:** Same as `series_counterflow_effectiveness`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`series_counterflow_effectiveness`](#series_counterflow_effectiveness) for the plain call. Use [`series_counterflow_effectiveness_propagate`](#series_counterflow_effectiveness_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `series_counterflow_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of exchanger units in counterflow series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### series_counterflow_effectiveness_propagate

**In plain words:** Same as `series_counterflow_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`series_counterflow_effectiveness_u`](#series_counterflow_effectiveness_u) for one measured number for each input. Use [`series_counterflow_effectiveness`](#series_counterflow_effectiveness) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_counterflow_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### series_counterflow_unit_effectiveness_u

**In plain words:** Same as `series_counterflow_unit_effectiveness`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`series_counterflow_unit_effectiveness`](#series_counterflow_unit_effectiveness) for the plain call. Use [`series_counterflow_unit_effectiveness_propagate`](#series_counterflow_unit_effectiveness_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `series_counterflow_unit_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of one unit of a counterflow series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### series_counterflow_unit_effectiveness_propagate

**In plain words:** Same as `series_counterflow_unit_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`series_counterflow_unit_effectiveness_u`](#series_counterflow_unit_effectiveness_u) for one measured number for each input. Use [`series_counterflow_unit_effectiveness`](#series_counterflow_unit_effectiveness) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_counterflow_unit_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### series_parallel_effectiveness_u

**In plain words:** Same as `series_parallel_effectiveness`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`series_parallel_effectiveness`](#series_parallel_effectiveness) for the plain call. Use [`series_parallel_effectiveness_propagate`](#series_parallel_effectiveness_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `series_parallel_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of exchanger units in parallel series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### series_parallel_effectiveness_propagate

**In plain words:** Same as `series_parallel_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`series_parallel_effectiveness_u`](#series_parallel_effectiveness_u) for one measured number for each input. Use [`series_parallel_effectiveness`](#series_parallel_effectiveness) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_parallel_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### series_parallel_unit_effectiveness_u

**In plain words:** Same as `series_parallel_unit_effectiveness`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`series_parallel_unit_effectiveness`](#series_parallel_unit_effectiveness) for the plain call. Use [`series_parallel_unit_effectiveness_propagate`](#series_parallel_unit_effectiveness_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `series_parallel_unit_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of one unit of a parallel series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### series_parallel_unit_effectiveness_propagate

**In plain words:** Same as `series_parallel_unit_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`series_parallel_unit_effectiveness_u`](#series_parallel_unit_effectiveness_u) for one measured number for each input. Use [`series_parallel_unit_effectiveness`](#series_parallel_unit_effectiveness) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_parallel_unit_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### counterflow_effectiveness_u

**In plain words:** Same as `counterflow_effectiveness`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`counterflow_effectiveness`](#counterflow_effectiveness) for the plain call. Use [`counterflow_effectiveness_propagate`](#counterflow_effectiveness_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `counterflow_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of a counterflow exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### counterflow_effectiveness_propagate

**In plain words:** Same as `counterflow_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`counterflow_effectiveness_u`](#counterflow_effectiveness_u) for one measured number for each input. Use [`counterflow_effectiveness`](#counterflow_effectiveness) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `counterflow_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### parallel_flow_effectiveness_u

**In plain words:** Same as `parallel_flow_effectiveness`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`parallel_flow_effectiveness`](#parallel_flow_effectiveness) for the plain call. Use [`parallel_flow_effectiveness_propagate`](#parallel_flow_effectiveness_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `parallel_flow_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of a parallel-flow exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### parallel_flow_effectiveness_propagate

**In plain words:** Same as `parallel_flow_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`parallel_flow_effectiveness_u`](#parallel_flow_effectiveness_u) for one measured number for each input. Use [`parallel_flow_effectiveness`](#parallel_flow_effectiveness) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `parallel_flow_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### phase_change_effectiveness_u

**In plain words:** Same as `phase_change_effectiveness`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`phase_change_effectiveness`](#phase_change_effectiveness) for the plain call. Use [`phase_change_effectiveness_propagate`](#phase_change_effectiveness_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of an exchanger with a phase change, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### phase_change_effectiveness_propagate

**In plain words:** Same as `phase_change_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`phase_change_effectiveness_u`](#phase_change_effectiveness_u) for one measured number for each input. Use [`phase_change_effectiveness`](#phase_change_effectiveness) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `phase_change_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### counterflow_temperatures_at_u

**In plain words:** Same as `counterflow_temperatures_at`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit. Where the two capacity rates are equal, the result carries the near_limit warning and the larger std_dev of the two sides. An output that has no finite single derivative is unavailable, with a reason, and the other outputs stay normal.

**How it fits:** Use [`counterflow_temperatures_at`](#counterflow_temperatures_at) for the plain call. Use [`counterflow_temperatures_at_propagate`](#counterflow_temperatures_at_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `counterflow_temperatures_at`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the two stream temperatures at a position of a counterflow exchanger), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### counterflow_temperatures_at_propagate

**In plain words:** Same as `counterflow_temperatures_at_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`counterflow_temperatures_at_u`](#counterflow_temperatures_at_u) for one measured number for each input. Use [`counterflow_temperatures_at`](#counterflow_temperatures_at) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `counterflow_temperatures_at_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### parallel_flow_temperatures_at_u

**In plain words:** Same as `parallel_flow_temperatures_at`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit. An output that has no finite single derivative is unavailable, with a reason, and the other outputs stay normal.

**How it fits:** Use [`parallel_flow_temperatures_at`](#parallel_flow_temperatures_at) for the plain call. Use [`parallel_flow_temperatures_at_propagate`](#parallel_flow_temperatures_at_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `parallel_flow_temperatures_at`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the two stream temperatures at a position of a parallel-flow exchanger), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### parallel_flow_temperatures_at_propagate

**In plain words:** Same as `parallel_flow_temperatures_at_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`parallel_flow_temperatures_at_u`](#parallel_flow_temperatures_at_u) for one measured number for each input. Use [`parallel_flow_temperatures_at`](#parallel_flow_temperatures_at) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `parallel_flow_temperatures_at_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### effectiveness_u

**In plain words:** Same as `effectiveness`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`effectiveness`](#effectiveness) for the plain call. Use [`effectiveness_propagate`](#effectiveness_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### effectiveness_propagate

**In plain words:** Same as `effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`effectiveness_u`](#effectiveness_u) for one measured number for each input. Use [`effectiveness`](#effectiveness) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### ntu_u

**In plain words:** Same as `ntu`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`ntu`](#ntu) for the plain call. Use [`ntu_propagate`](#ntu_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `ntu`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The number of transfer units of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### ntu_propagate

**In plain words:** Same as `ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`ntu_u`](#ntu_u) for one measured number for each input. Use [`ntu`](#ntu) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `ntu_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### rate_u

**In plain words:** Same as `rate`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit. Where the two capacity rates are equal, the result carries the near_limit warning and the larger std_dev of the two sides. An output that has no finite single derivative is unavailable, with a reason, and the other outputs stay normal.

**How it fits:** Use [`rate`](#rate) for the plain call. Use [`rate_propagate`](#rate_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `rate`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the duty and the two outlet temperatures), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### rate_propagate

**In plain words:** Same as `rate_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`rate_u`](#rate_u) for one measured number for each input. Use [`rate`](#rate) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `rate_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### size_ua_u

**In plain words:** Same as `size_ua`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit. Where the two capacity rates are equal, the result carries the near_limit warning and the larger std_dev of the two sides.

**How it fits:** Use [`size_ua`](#size_ua) for the plain call. Use [`size_ua_propagate`](#size_ua_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for each real input of `size_ua`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The UA that gives a duty, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### size_ua_propagate

**In plain words:** Same as `size_ua_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`size_ua_u`](#size_ua_u) for one measured number for each input. Use [`size_ua`](#size_ua) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `size_ua_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

## COBOL names

In COBOL each function has the C name `rm_hx_<function>`. The uncertain form is the paragraph `RM-HX-<FUNCTION>-U`, which takes a value and a standard deviation for each input in the order of the plain call and sets a note field. The COBOL page is `cobol/README.md`. Plain calls do not change.

## Words to know

- **[Stream](https://en.wikipedia.org/wiki/Fluid_dynamics):** one flow of liquid or gas through the exchanger.
- **[Inlet and outlet](https://en.wikipedia.org/wiki/Heat_exchanger):** the places where a stream enters and leaves the exchanger.
- **[Temperature](https://en.wikipedia.org/wiki/Temperature):** a measure of how hot a stream is, for example in degrees Celsius (°C).
- **[Temperature difference](https://en.wikipedia.org/wiki/Temperature):** the amount by which two temperatures differ, in kelvins (K) or degrees Celsius.
- **[Heat duty](https://en.wikipedia.org/wiki/Heat_transfer):** heat moved per second, for example in watts (W).
- **[Heat capacity rate](https://en.wikipedia.org/wiki/Heat_capacity_rate):** heat needed per second to warm a stream by one degree, for example in W/K.
- **[Cmin and Cmax](https://en.wikipedia.org/wiki/Heat_capacity_rate):** the smaller and larger heat capacity rates of the two streams.
- **[Capacity ratio (Cr)](https://en.wikipedia.org/wiki/Heat_capacity_rate):** Cmin divided by Cmax, with no unit.
- **[Conductance (UA)](https://en.wikipedia.org/wiki/Thermal_conductance_and_resistance):** the ability of the whole exchanger to pass heat, for example in W/K.
- **[Number of transfer units (NTU)](https://en.wikipedia.org/wiki/NTU_method):** conductance divided by Cmin, a measure of exchanger size with no unit.
- **[Effectiveness](https://en.wikipedia.org/wiki/NTU_method):** the actual heat duty divided by the largest possible duty for the inlet conditions.
- **[Counterflow](https://en.wikipedia.org/wiki/Countercurrent_exchange):** the two streams move in opposite directions.
- **[Parallel flow](https://en.wikipedia.org/wiki/Heat_exchanger):** the two streams move in the same direction.
- **[Crossflow](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger):** the two streams move across each other's direction.
- **[Mixed stream](https://en.wikipedia.org/wiki/Heat_exchanger):** a stream that can mix across its width inside the exchanger.
- **[Unmixed stream](https://en.wikipedia.org/wiki/Heat_exchanger):** a stream kept in separate channels across its width inside the exchanger.
- **[Phase change](https://en.wikipedia.org/wiki/Phase_transition):** a liquid becomes a gas, or a gas becomes a liquid, at a fixed temperature in this model.
- **[Shell and tube](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger):** one stream moves inside tubes and the other moves around them inside a casing.
- **[Shell pass](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger):** one passage through a casing; this library models equal casings in counterflow series.
- **[Tube pass](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger):** one passage through the tubes; the shell_tube functions use an even number, while the later TEMA functions specify their own pass count.
- **[Series](https://en.wikipedia.org/wiki/Heat_exchanger):** several exchanger units connected so each stream passes through them in turn.
- **[Log mean temperature difference (LMTD)](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference):** a mean of the two end temperature differences that accounts for their change along an exchanger.
- **[Correction factor (F)](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference):** a number that adjusts counterflow LMTD for another flow arrangement.
- **[P](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference):** the temperature change of a chosen stream divided by the difference between the other inlet and its inlet.
- **[R](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference):** the temperature change of the other stream divided by that of the chosen stream.
- **[Arrangement](https://en.wikipedia.org/wiki/Heat_exchanger):** the selected flow direction and mixing pattern.
- **[Finite number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a number that is neither infinity nor NaN, the special value for an undefined number.
- **[Floating point](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a computer number format with limited accuracy; Rust offers `f32` and the more precise `f64` here.
- **[Float](https://en.wikipedia.org/wiki/Trait_(computer_programming)):** the Rust trait that supplies number operations for `f32` and `f64`.
- **[Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) and [exponential](https://en.wikipedia.org/wiki/Exponential_function):** inverse number operations based on the mathematical constant e, about 2.718.
- **[libm](https://en.wikipedia.org/wiki/C_mathematical_functions):** the math package used for square roots, logarithms and exponentials.
- **[Solver](https://en.wikipedia.org/wiki/Root-finding_algorithms):** a calculation that tries successive values until it finds the requested answer.

- **[Heat balance](https://en.wikipedia.org/wiki/Conservation_of_energy):** heat lost by the hot stream equals heat gained by the cold stream in this model.
- **[Inverse](https://en.wikipedia.org/wiki/Inverse_function):** a calculation that works backward from a result to the input that produces it.
- **[Unitless or dimensionless](https://en.wikipedia.org/wiki/Dimensionless_quantity):** a ratio whose units cancel, such as NTU, Cr, P or R.
- **[Poisson tails](https://en.wikipedia.org/wiki/Poisson_distribution):** sums of probabilities above a chosen count; here they are a way to evaluate the exact crossflow series, not random heat-flow inputs.
- **[Power series](https://en.wikipedia.org/wiki/Power_series):** a sum of terms made from successive powers of a number.
- **[Cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation):** loss of useful digits when nearly equal computed numbers are subtracted.
- **[Root and bracket](https://en.wikipedia.org/wiki/Root-finding_algorithms#Bracketing_methods):** a root makes a calculated difference zero; a bracket is an interval whose endpoints enclose that root.
- **[Slope and peak](https://en.wikipedia.org/wiki/Derivative):** slope measures how a result changes with its input; a peak is a highest value on the range being searched.
- **[Rising branch](https://en.wikipedia.org/wiki/Monotonic_function):** the part of a curve where the result increases as the input increases.
- **[Golden-section search](https://en.wikipedia.org/wiki/Golden-section_search):** a search that narrows an interval around a peak or a minimum using two interior trial points.
- **[Matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential):** the exponential operation extended to an array of numbers, used here to solve linked temperature balances.
- **[TEMA](https://en.wikipedia.org/wiki/Tubular_Exchanger_Manufacturers_Association):** the Tubular Exchanger Manufacturers Association; F, J and X name shell flow patterns, not correction-factor values.
- **[Baffle](https://en.wikipedia.org/wiki/Baffle_(heat_transfer)):** a partition that guides a stream along a chosen path inside a shell.
- **[Shell-side convention](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger):** Cs is the shell heat capacity rate and Ct the tube heat capacity rate; ntu1 = UA / Cs and r = Cs / Ct, so r may exceed 1.
- **[NaN](https://en.wikipedia.org/wiki/NaN):** not a number, the floating-point value used for undefined numerical results.
- **[Infinity](https://en.wikipedia.org/wiki/Infinity):** a special floating-point value beyond finite numbers; it can also represent overflow.
- **[Rounding](https://en.wikipedia.org/wiki/Rounding):** replacing a number by a nearby value that the chosen format can store; ties to even selects the value with an even last stored bit.
- **[Overflow and underflow](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** overflow exceeds the largest finite magnitude; underflow produces a very small value that may lose precision or round to zero.
- **[Sign bit](https://en.wikipedia.org/wiki/Signed_number_representations):** the binary digit that records whether a floating-point number has a negative sign.
- **[Square root](https://en.wikipedia.org/wiki/Square_root):** the nonnegative number whose square equals the input, for a nonnegative input.
- **[Absolute value](https://en.wikipedia.org/wiki/Absolute_value):** the magnitude of a number without a negative sign.
- **[Minimum and maximum](https://en.wikipedia.org/wiki/Maximum_and_minimum):** the smaller and larger of two numbers, subject here to the stated NaN rules.
- **[Scalar and batch](https://en.wikipedia.org/wiki/Array_data_structure):** a scalar call handles one set of inputs; a batch call handles a sequence of sets.
- **[Slice](https://en.wikipedia.org/wiki/Array_data_structure):** a view of a sequence of values; all slices in the batch call must have matching lengths.
- **[Trait](https://en.wikipedia.org/wiki/Trait_(computer_programming)):** a Rust interface that lists operations supplied by a number type; Float accepts only f32 and f64.
- **[f32 and f64](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** the 32-bit and 64-bit floating-point formats; f64 usually retains more significant digits.
- **[Bit](https://en.wikipedia.org/wiki/Bit):** one binary digit; matching bits means the stored results are identical.
- **[Dispatcher](https://en.wikipedia.org/wiki/Dispatch_table):** a function that selects another calculation from an arrangement value.
- **[Temperature profile](https://en.wikipedia.org/wiki/Temperature):** the temperature of each stream as position changes along the exchanger.
- **[Exponential small-argument operation](https://en.wikipedia.org/wiki/Exponential_function):** exp_m1 computes exp(x) minus 1 while retaining accuracy near x = 0.
- **[Logarithm small-argument operation](https://en.wikipedia.org/wiki/Natural_logarithm):** ln_1p computes ln(1 + x) while retaining accuracy near x = 0.
- **[Precision](https://en.wikipedia.org/wiki/Significant_figures):** how many significant digits a format or calculation retains.
- **[Weight](https://en.wikipedia.org/wiki/Poisson_distribution):** the relative size of a probability term in the series sum.
- **[Transcendental function](https://en.wikipedia.org/wiki/Transcendental_function):** a function such as an exponential or logarithm; these operations use libm here.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### correction_factor_u

**In plain words:** Same as `correction_factor`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`correction_factor`](#correction_factor) for the plain call. Use [`correction_factor_propagate`](#correction_factor_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for p and for r, in the same order; the arrangement stays plain.

**Result:** The correction factor with its std_dev and a near_limit warning when p or r is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### correction_factor_propagate

**In plain words:** Same as `correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`correction_factor_u`](#correction_factor_u) for one measured number for each input. Use [`correction_factor`](#correction_factor) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix; a root search uses the implicit derivative.

### crossflow_both_mixed_peak_u

**In plain words:** Same as `crossflow_both_mixed_peak`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak) for the plain call. Use [`crossflow_both_mixed_peak_propagate`](#crossflow_both_mixed_peak_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for cr.

**Result:** The NTU and the effectiveness at the peak, each with its std_dev; an output with no finite single derivative is unavailable with a reason and the other stays normal.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### crossflow_both_mixed_peak_propagate

**In plain words:** Same as `crossflow_both_mixed_peak_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`crossflow_both_mixed_peak_u`](#crossflow_both_mixed_peak_u) for one measured number for each input. Use [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `crossflow_both_mixed_peak_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix; a root search uses the implicit derivative.

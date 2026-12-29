# Release notes

This library calculates heat transfer between two streams.
The releases below are available from the named package registries.

The repository also has a C library and bindings for Perl, MATLAB and Octave, and Excel.
Build these from a checkout; they have no package-registry release.
The C library supports both number formats and builds as a static or shared library.
Install the Go module with `go get ricemath.com/ht-hx@latest` (v0.1.2 is released), or build it from a checkout.
See [the Go build instructions](docs/go.md).

## Unreleased

- Ada gate: a missing `gprbuild` now fails the library build, AUnit test and example checks instead of skipping them.

- Performance: the AVX2 kernels of `batch::p_and_r_batch` (feature `simd`) load the slices directly and check a group with one mask; they are now about three times faster than the scalar loop (were slower). Same result bits. See `docs/benchmarks.md`.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation; the Languages line links to them.
- C library: the shared library now names itself (SONAME on Linux, `@rpath` install name on macOS), so a program that links with it still starts after the library is moved out of the build folder.
- Licences: `NOTICE` carries the licence texts of the crates that compiled packages contain (written by `tools/third_party_notices.py --write`, checked by the gate). The wheel, the npm package and the C archive carry `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`, and the gate checks that the copies equal the root files (`tools/check_notice_copies.py`). `libm` is listed as MIT only.
- Package tests: the gate unpacks the crate package and runs its tests there with no python3, node or git; `release-ci.yml` tests the unpacked package on each system; tests of the repository itself (Ada, COBOL, Fortran, Python, C ABI, docs checks) are left out of `include` and still run in the gate.
- Rust API (for release 0.2.0): `uncertain::{Measured, Uncertain, Warning, WarningKind, Unavailable, Field}` are now the shared types of the ricemath libraries (`ricemath_core::measured`, alias `num_core`), so a measured value of this library goes into another ricemath library. `Measured::new` returns the shared `num_core::measured::UncertainError`; `From` turns it into this library's `UncertainError` with the same texts. The fields of `Measured` are read with `value()` and `std_dev()`. `uncertain::Fraction` is exported for `Measured::from_fraction`. Results, C, wasm and Python do not change. `tools/check_core_snapshot.py` checks the vendored copy in the gate.
- Ada: the gate puts `$HOME/.local/opt/gnatcheck/gate-bin` at the front of `PATH` when it exists, so `gnatcheck` runs where it is installed (the `SKIPPED: gnatcheck` line stays where it is not). `ada/gnatcheck.rules` uses the rule name `Metrics_Cyclomatic_Complexity:20` (the old name `Cyclomatic_Complexity` is unknown to gnatcheck, so it was never checked). When `gprbuild` is found, a missing or broken AUnit makes the gate red and names AUnit; `/usr/share/gpr` is added to `GPR_PROJECT_PATH`.
- CI: the `gate` workflow runs on push only for `main`, `dev-*`, `release/**` and tags, and on pull requests; one run per ref replaces an older run of the same branch, except for tags and release branches.
- Excel XLL: add the 50 uncertain forms `HX.<NAME>_U` (a standard deviation for each real input; value, std_dev and note for each output); `tools/gen_xll_uncertain.py` writes the list and the replay test checks each form against the plain result.
- Fortran: add the twelve shell functions `shell_f_*`, `shell_j_*`, `shell_x_*` and `shell_j2_*` (p, ntu1, correction factor) with their uncertain overloads; `fortran/test/test_shell.f90` replays the reference rows and `fortran/test/test_coverage.f90` checks the C header against the module.
- Ada: the gate runs `tools/check_ada_uncertainty.py` (no `--half`) and fails when a C uncertainty form has no Ada form; `docs/ada.md` lists every Ada uncertainty function and has a plain and an uncertainty example (`ada/examples/hx_uncertain_example_main.adb`) whose output the gate compares with the page.
- Ada: a failed `gnatcheck` step in the gate prints each finding (file, line, column and rule) from `gnatcheck.out` in the Ada object folder, or the gnatcheck output and the path it looked for; it does not print findings of an earlier run.
- Go: `U` and `Propagate` forms for the F, J, X and J2 shell functions and the both-mixed crossflow correction factor; a gate test checks the C header against `go/`.

- Ada: `Phase_Change_Ntu` has a Measured overload in `Ricemath_Measured_Inverse`. The other second-half functions remain; the checker lists them.
- Ada: `tools/check_ada_uncertainty.py` lists the C uncertainty functions that `ada/` does not have; the packages `Ricemath_Measured_Inverse` (counterflow and parallel-flow NTU) and `Ricemath_Measured_Lmtd` (log mean, counterflow and parallel-flow LMTD) add Measured overloads. The remaining first-half functions follow in a later task.
- Python: `wheels.yml` builds a source package (`extra-sdist`) and wheels for free-threaded Python 3.14t (`extra-freethreaded-*`); neither goes to PyPI yet.
- C: the release has archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for x86-64-v3 and x86-64-v4 on Linux and Windows (fused multiply-add off, replayed against the baseline results); the normal archives do not change. See `docs/c-api.md`.

- Go: add `U` and `Propagate` forms of `CrossflowUnmixedEffectiveness`, `CrossflowUnmixedEffectivenessApprox`, `CrossflowUnmixedNtu`, the five mixed cross-flow effectiveness and NTU functions, and `CrossflowBothMixedPeak` (one `Result` for each output). Plain calls do not change.
- Go: add `U` and `Propagate` forms of `ShellTubeEffectiveness`, `ShellTubeNtu`, the four series functions, `ShellTubeCorrectionFactor`, `ShellTubeMaxP`, `CorrectionFactor`, `Effectiveness`, `Ntu`, `Rate` (one `Result` for each output) and `SizeUa`. Plain calls do not change.

- Go: `docs/go.md` has a later section that shows the plain and the uncertain call side by side (the `near_limit` warning, an unavailable output and `Propagate` with a correlation matrix). Tests check that every in-scope function has `U` and `Propagate` forms or is named in the line 'Not in this language' of `docs/uncertainty-scope.md`. Plain calls do not change.
- Python and R: every in-scope function accepts uncertain numbers under the same name; plain calls do not change. A `near_limit` warning marks a result near a corner or input limit. See `docs/python.md` and `r/README.md`.
- COBOL: add the copybooks `RMHXUDATA` and `RMHXUCALL` with a `-U` entry for each in-scope function (it calls the C function with the ending `_propagate`), a note field and the call `RM-HX-NOTE-TEXT-U`, and the example `cobol/example/uncertain-exchanger.cob`. Plain calls do not change.
- Java: every in-scope method of `Hthx` has a same-name overload that takes `Measured` (value and standard deviation) and returns an `UncertainResult` with `value`, `stdDev`, `gradient` and `warnings`; plain calls do not change. A `near_limit` warning marks a result near a corner or input limit.
- C#: every in-scope method of `Hthx` has a same-name overload that takes `Measured` (value and standard deviation) and returns an `UncertainResult` with `Value`, `StdDev`, `Gradient` and `Warnings`; `Uncertain.Propagate` takes spans and a correlation matrix. Plain calls do not change. A seam jump makes the output unavailable, with the reason. See `csharp/README.md`.
- Fortran: add the module `ricemath_hx_uncertain` with `hx_measured`, `hx_uncertain` and same-name uncertain forms of the in-scope functions, with an optional correlation matrix. Plain calls do not change.
- JavaScript: every function member of `@ricemath/ht-hx` accepts `{ value, stdDev }` arguments under the same name and returns `value`, `stdDev`, `gradient` and `warnings`; plain calls do not change. The `.d.ts` file has the uncertain overload after the plain signature. New module exports: `rm_hx_wasm_call_u` and `rm_hx_wasm_call_u_f32`.
- JavaScript: a `near_limit` warning calls `console.warn`; a seam jump gives a null output with a reason in `unavailable`; a bad `stdDev` and an `Uncertain` object of the RiceMath uncertain library throw.
- Perl: every function of `Math::RiceMath::HtHx` accepts `{ value => ..., std_dev => ... }` arguments under the same name and returns `value`, `std_dev`, `gradient` and `warnings`; an optional last argument `{ correlation => [[...]] }` gives the full variance sum. Plain calls do not change.
- Perl: a `near_limit` warning calls `carp`; a seam jump gives an `undef` output with a reason in `unavailable`; a bad `std_dev` and an `Uncertain` object of the RiceMath uncertain library die.
- MATLAB and Octave: every in-scope function of `ricemath.hthx` accepts a scalar struct with the fields `value` and `std_dev` under the same name and returns `value`, `std_dev`, `gradient` and `unavailable`; `ricemath.hthx.propagate` takes a correlation matrix. Plain calls do not change.
- MATLAB and Octave: a `near_limit` warning calls `warning` with the identifier `ricemath:hthx:near_limit`; a seam jump gives a NaN output with a reason in `unavailable`; a bad `std_dev` and an array of structs give an error.
- Ada: add `Measured` and same-name overloads of `Counterflow_Effectiveness`, `Parallel_Flow_Effectiveness` and `Phase_Change_Effectiveness` with std_dev, gradient and a note. Plain calls do not change; the other functions follow.
- Add `crossflow_both_mixed_f::crossflow_both_mixed_correction_factor`, the F factor of crossflow with both fluids mixed.
- Add the TEMA F, J (one tube pass) and X shells in P-NTU form: `shell_f_*`, `shell_j_*`, `shell_x_*` (P, NTU1 and F factor); H and J with two tube passes are not yet in.
- Add the F, J, X and J2 shell functions and the both-mixed crossflow F factor to Python (ctypes and pyo3), Perl and R, with tests against the reference files.
- Add the both-mixed crossflow F factor `crossflow_both_mixed_correction_factor` to Fortran, COBOL, Go and Ada, with tests against the reference files.
- Add optional AVX2 kernels for `batch::p_and_r_batch` with the `simd` feature.
- Add ARM64 NEON kernels for the same function, with and without `std`.
- Check AVX2 support at run time with `std`. Keep scalar kernels on x86 without `std`.
- Require ARM64 tools and test NEON kernels under QEMU in the gate.
- Keep each lane bit-identical to its scalar result.

## Rust and Python 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-24
- Go 0.1.2: 2026-12-24
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## JavaScript and TypeScript 0.1.1 — 2026-12-12

- Install `@ricemath/ht-hx` from npm.
- Call the heat-exchanger calculations from JavaScript or TypeScript through WebAssembly.
- Use double-precision or single-precision numbers for the calculations.

## Python 0.1.1 — 2026-12-11

- Install `pyrmathhthx` from PyPI.
- Call the heat-exchanger calculations from Python.
- Use double-precision or single-precision calls.

## Rust 0.1.1 — 2026-12-08

- Install `ricemath-ht-hx` version 0.1.1 from crates.io.
- Use the heat-exchanger calculations described below with `f32` or `f64` numbers.

## Rust 0.1.0 — 2026-12-08

- Find how much of the possible heat an exchanger moves for a known size.
- Find the size needed to move a requested share of heat.
- Calculate counterflow, parallel flow, phase change, shell-and-tube and crossflow devices.
  Counterflow means the streams travel in opposite directions.
  Parallel flow means they travel in the same direction.
  Crossflow means their paths cross.
  Phase change means a liquid boils or a gas condenses at a fixed temperature in this model.
- Find the log mean temperature difference: one mean of the temperature differences at the two ends.
- Find the factor that adjusts that mean for shell-and-tube devices.
- Find heat duty, the heat moved per second, and the two outlet temperatures.
- Choose single precision (`f32`) or double precision (`f64`).
- Use the library without the Rust standard library by disabling the default `std` feature.
  Calculations need no memory allocation.


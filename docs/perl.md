# Perl binding

## Status

`Math::RiceMath::HtHx` version 0.1.0 is in `perl/` and is not on CPAN.
It exposes all 37 C calculations in double and single precision. Nothing in
this setup publishes a distribution.

## Why this route

FFI::Platypus calls the [C library](c-api.md), which calls the Rust core.
The binding contains no heat exchanger formulas. At a given precision, its
results have the same bits as the C library and Rust core. FFI::Platypus 2.00
or later is the only runtime dependency outside the Perl standard library.
Test2::V0 is required for the tests.

## Setup

Use Perl 5.20 or later, Cargo, and the dependencies above. From the repository
root, build the shared library and run the example on Linux:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ht-hx-capi
perl -I perl/lib perl/examples/example.pl
```

The loader uses `target/release/libricemath_ht_hx_capi.so` relative to the
checkout, independently of the current directory. On macOS it uses `.dylib`.
Set `RICEMATH_HT_HX_LIB` to the absolute shared-library path to override it:

```sh
export RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so"
perl -I perl/lib perl/examples/example.pl
```

To install the Perl modules locally, run the following in `perl/` with a
writable installation prefix (replace the path):

```sh
perl Makefile.PL INSTALL_BASE=/path/to/perl-prefix
make
make install
```

Add that prefix's `lib/perl5` to `PERL5LIB`. An installed binding still needs
the separately built shared library; set `RICEMATH_HT_HX_LIB` to its absolute
path. The Perl tarball does not bundle or build the Rust or C libraries.

## API

Import names explicitly with `use Math::RiceMath::HtHx qw(counterflow_ntu);`.
There are no default exports. Arguments are positional, in the order below.
Every row names both exports: the unsuffixed function computes in f64;
`_f32` rounds inputs to f32 and computes in f32, returning the result as a Perl
number. Structured results have the same shape in both precisions.

Use one temperature unit throughout, and consistent capacity-rate, UA and
duty units, for example degrees C, W/K, W/K and W. Temperature differences are
in K for this example. NTU, `cr`, effectiveness, P, R and F are dimensionless.
`cr = Cmin / Cmax`; NTU is UA / Cmin. Counts are positive integers in the
uint32 range. The wrapper checks arity; callers must supply numeric arguments
of the documented types and counts that fit uint32.

An `arrangement` argument (also named `a` in the module) is a C arrangement
code: 0 counterflow, 1 parallel flow, 2 shell-and-tube, 3 crossflow unmixed,
4 crossflow Cmax mixed, 5 crossflow Cmin mixed, or 6 crossflow both mixed.
Use `[2, shell_passes]` for shell-and-tube; the wrapper supplies the separate
C shell-count argument. A scalar code supplies a zero shell count, so scalar
2 is invalid for calculations requiring a positive shell count.

| Functions (f64 / f32) | Arguments in order | Result |
|---|---|---|
| `crossflow_cmax_mixed_effectiveness` / `crossflow_cmax_mixed_effectiveness_f32` | `ntu, cr` | Effectiveness |
| `crossflow_cmin_mixed_effectiveness` / `crossflow_cmin_mixed_effectiveness_f32` | `ntu, cr` | Effectiveness |
| `crossflow_both_mixed_effectiveness` / `crossflow_both_mixed_effectiveness_f32` | `ntu, cr` | Effectiveness |
| `crossflow_cmax_mixed_ntu` / `crossflow_cmax_mixed_ntu_f32` | `effectiveness, cr` | NTU |
| `crossflow_cmin_mixed_ntu` / `crossflow_cmin_mixed_ntu_f32` | `effectiveness, cr` | NTU |
| `crossflow_both_mixed_peak` / `crossflow_both_mixed_peak_f32` | `cr` | Hashref: `ntu`, `effectiveness` at the peak |
| `crossflow_both_mixed_ntu` / `crossflow_both_mixed_ntu_f32` | `effectiveness, cr` | NTU |
| `crossflow_unmixed_effectiveness` / `crossflow_unmixed_effectiveness_f32` | `ntu, cr` | Effectiveness |
| `crossflow_unmixed_effectiveness_approx` / `crossflow_unmixed_effectiveness_approx_f32` | `ntu, cr` | Effectiveness |
| `crossflow_unmixed_ntu` / `crossflow_unmixed_ntu_f32` | `effectiveness, cr` | NTU |
| `counterflow_ntu` / `counterflow_ntu_f32` | `effectiveness, cr` | NTU |
| `parallel_flow_ntu` / `parallel_flow_ntu_f32` | `effectiveness, cr` | NTU |
| `phase_change_ntu` / `phase_change_ntu_f32` | `effectiveness` | NTU |
| `shell_tube_correction_factor` / `shell_tube_correction_factor_f32` | `p, r, shell_passes` | Correction factor F |
| `shell_tube_max_p` / `shell_tube_max_p_f32` | `r, shell_passes` | Limiting P |
| `correction_factor` / `correction_factor_f32` | `arrangement, p, r` | Correction factor F |
| `log_mean_temperature_difference` / `log_mean_temperature_difference_f32` | `dt_a, dt_b` | Mean temperature difference |
| `counterflow_lmtd` / `counterflow_lmtd_f32` | `t_hot_in, t_hot_out, t_cold_in, t_cold_out` | Mean temperature difference |
| `parallel_flow_lmtd` / `parallel_flow_lmtd_f32` | `t_hot_in, t_hot_out, t_cold_in, t_cold_out` | Mean temperature difference |
| `p_and_r` / `p_and_r_f32` | `t_in, t_out, t_other_in, t_other_out` | Arrayref: `[p, r]` |
| `mean_temperature_difference` / `mean_temperature_difference_f32` | `arrangement, t_hot_in, t_hot_out, t_cold_in, t_cold_out` | Mean temperature difference |
| `ua_from_temperatures` / `ua_from_temperatures_f32` | `arrangement, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty` | UA in capacity-rate units |
| `shell_tube_effectiveness` / `shell_tube_effectiveness_f32` | `ntu, cr, shell_passes` | Effectiveness |
| `shell_tube_ntu` / `shell_tube_ntu_f32` | `effectiveness, cr, shell_passes` | NTU |
| `series_counterflow_effectiveness` / `series_counterflow_effectiveness_f32` | `unit_effectiveness, cr, units` | Effectiveness |
| `series_counterflow_unit_effectiveness` / `series_counterflow_unit_effectiveness_f32` | `effectiveness, cr, units` | Effectiveness |
| `series_parallel_effectiveness` / `series_parallel_effectiveness_f32` | `unit_effectiveness, cr, units` | Effectiveness |
| `series_parallel_unit_effectiveness` / `series_parallel_unit_effectiveness_f32` | `effectiveness, cr, units` | Effectiveness |
| `counterflow_effectiveness` / `counterflow_effectiveness_f32` | `ntu, cr` | Effectiveness |
| `parallel_flow_effectiveness` / `parallel_flow_effectiveness_f32` | `ntu, cr` | Effectiveness |
| `phase_change_effectiveness` / `phase_change_effectiveness_f32` | `ntu` | Effectiveness |
| `counterflow_temperatures_at` / `counterflow_temperatures_at_f32` | `t_hot_in, t_cold_in, c_hot, c_cold, ua, z` | Arrayref: `[t_hot, t_cold]` at position z |
| `parallel_flow_temperatures_at` / `parallel_flow_temperatures_at_f32` | `t_hot_in, t_cold_in, c_hot, c_cold, ua, z` | Arrayref: `[t_hot, t_cold]` at position z |
| `effectiveness` / `effectiveness_f32` | `arrangement, ntu, cr` | Effectiveness |
| `rate` / `rate_f32` | `arrangement, t_hot_in, t_cold_in, c_hot, c_cold, ua` | Hashref: `duty`, `t_hot_out`, `t_cold_out` |
| `ntu` / `ntu_f32` | `arrangement, effectiveness, cr` | NTU |
| `size_ua` / `size_ua_f32` | `arrangement, t_hot_in, t_cold_in, c_hot, c_cold, duty` | UA in capacity-rate units |

NTU must be finite and nonnegative; `cr` and effectiveness must be in [0, 1].
Inverse functions require an attainable target below their finite-result limit.
The both-mixed inverse chooses the rising branch below the peak.
Both-unmixed exact effectiveness accepts NTU up to 1e6; the `_approx` function
uses the empirical approximation. Direct log mean requires positive finite
end differences; four-temperature LMTD requires positive end differences.
P is in [0, 1], R is finite and nonnegative, and P must be below the correction
factor's limiting value. Both-mixed correction factors are unsupported.
For rating and sizing, capacity rates must be finite and positive, hot inlet
must be at least cold inlet, and UA or duty must be finite and nonnegative.
Profiles use position `z` in [0, 1]. See the [specifications](../spec/) for the
individual domains and boundary cases.

## Errors

A failed C call throws an object derived from `Math::RiceMath::HtHx::Error`.
Catch it with `eval`, save `$@` immediately, and use `->isa` to distinguish
these subclasses (with the prefix `Math::RiceMath::HtHx::Error::`):

| Subclass | Meaning |
|---|---|
| `InvalidInput` | Input outside its domain |
| `NoValue` | No finite result for the valid inputs |
| `NoConvergence` | Iteration limit reached |
| `NullPointer` | Null C output pointer |
| `Panic` | C boundary caught a Rust panic |
| `UnknownError` | Unrecognized core error |
| `LibraryNotFound` | Shared library missing; message gives the override and repository paths |

C errors expose `status`, `kind`, `kind_name`, `position`, `field` and `reason`
as methods. `position` is the zero-based **C** argument position, including
the separate shell-count argument for arrangement dispatchers; it is undefined
for unnamed errors. Exceptions stringify to a message. `LibraryNotFound` is a
loader exception and has no C detail fields.

`expected`, `found`, `index`, `expected_value` and `found_value` are defined
only when their C detail bits are set. Heat exchanger errors currently set
none of those bits. Each call owns its error detail; no error state is retained
between calls. An incorrect argument count raises a plain Perl exception,
so rethrow exceptions that are not the typed error you intend to handle.

## Lint and tests

From the repository root, `tools/gate.sh` runs the project checks, ending in
`GATE GREEN` on success. Its Perl steps are:

- `perl -Iperl/lib -c` for each module, test and script, plus `podchecker` for modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source file.
- A release C-library build and Rust reference-result generation, then
  `prove -I perl/lib -r perl/t` with `RICEMATH_HT_HX_LIB` and
  `RICEMATH_HT_HX_RESULTS` pointing to the built library and generated results.

The gate reports skipped optional checks when their tools or dependencies are
missing. A lint exception must name its policy and explain why, using
`## no critic (Policy::Name) -- reason`.

`perl/t/20-docs.t` compares the script below with the example file, runs it,
compares each output line with the marked block, and checks every optional
export appears in this document. `perl/t/21-dist.t` copies the distribution to
a temporary directory outside the checkout, then runs `perl Makefile.PL`,
`make distcheck` and `make dist`, and checks the tarball contains the sources.
It skips with a reason if make is missing. It leaves no build or archive files
in the checkout. Neither test uploads anything to CPAN.

## Example

Run [perl/examples/example.pl](../perl/examples/example.pl) with `perl -I perl/lib`
as shown above. The rating inputs use degrees C and W/K; its outputs are duty
in W, hot outlet and cold outlet in degrees C. The final call demonstrates
catching an invalid-input object.

```perl
#!/usr/bin/env perl
package main;
use 5.020;
use strict;
use warnings;
use Carp                 qw(croak);
use English              qw(-no_match_vars);
use Scalar::Util         qw(blessed);
use Math::RiceMath::HtHx qw(
    counterflow_effectiveness counterflow_ntu shell_tube_effectiveness
    counterflow_lmtd rate
);

printf "counterflow effectiveness: %.6f\n", counterflow_effectiveness( 2, 0.5 );
printf "counterflow NTU: %.6f\n",           counterflow_ntu( 0.5, 0.5 );
printf "shell tube effectiveness: %.6f\n",  shell_tube_effectiveness( 2, 0.5, 2 );
printf "counterflow LMTD: %.6f\n",          counterflow_lmtd( 100, 60, 20, 40 );
my $rating = rate( 0, 100, 20, 2, 3, 4 );
printf "rating: %.6f %.6f %.6f\n", @{$rating}{qw(duty t_hot_out t_cold_out)};

my $success = eval { counterflow_effectiveness( -1, 0.5 ); 1; };
if ( !$success ) {
    my $error = $EVAL_ERROR;
    croak $error if !blessed($error) || !$error->isa('Math::RiceMath::HtHx::Error::InvalidInput');
    printf "error: %s field=%s position=%d\n", $error->kind_name, $error->field, $error->position;
}
```

<!-- expected output of perl/examples/example.pl -->
```text
counterflow effectiveness: 0.774600
counterflow NTU: 0.810930
shell tube effectiveness: 0.752227
counterflow LMTD: 49.326069
rating: 118.368050 40.815975 59.456017
error: invalid_input field=ntu position=0
```

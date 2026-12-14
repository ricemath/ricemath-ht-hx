"""Assemble README.md from the old README, docs/pages/functions.md, CHANGELOG.md and gen_readme.py output."""
import json, pathlib, re, subprocess
R = pathlib.Path('.')
G = R / 'target/gen'
BASE = "https://github.com/ricemath/ricemath-ht-hx/blob/main/"
chk = (R/'tools/check_pages.py').read_text()
ns = {}
exec(compile(chk.split('ROOT = Path')[0], 'chk', 'exec'), ns)
LANG, FOOT = ns['LANGUAGES'], ns['FOOTER']
old = subprocess.run(['git', 'show', '3704cf6e:README.md'], capture_output=True, text=True).stdout
fm = (R/'docs/pages/functions.md').read_text()
desc = re.search(r'## In plain words\n\n(.*?)\n\n## ', fm, re.S).group(1)
data = json.load(open(G/'data.json'))
outs = data['outs']
sections = (G/'sections.md').read_text().replace('\n- **Call:**', '\n\n- **Call:**')
table = re.search(r'(\| Function \| Returns.*?)\n\n', old, re.S).group(1)
table = re.sub(r'^\| (`\w+`) \|', lambda m: '| [%s](#%s) |' % (m.group(1), m.group(1).strip('`')), table, flags=re.M)
mods = {}
for f in sorted(pathlib.Path('src').glob('*.rs')):
    for n in re.findall(r'^pub fn (\w+)', f.read_text(), re.M): mods[n] = f.stem
root_names = set(re.findall(r'\| \[`(\w+)`\]', table))
others = [n for n in data['names'] if n not in root_names]
other_list = '\n'.join('- [`%s`](#%s): `ricemath_ht_hx::%s::%s`.' % (n, n, mods[n], n) if n in mods else '- [`%s`](#%s): a method of the `Float` trait.' % (n, n) for n in others)
guide = re.search(r'## What you can calculate\n\n(.*?)\n\nThe \[guide index', old, re.S).group(1)
guide = guide.replace('](docs/', '](' + BASE + 'docs/')
plate = re.search(r'(Release 0\.1 has no plate.*?parallel_flow_ntu`\.)', old, re.S).group(1)
log = (R/'CHANGELOG.md').read_text()
notes = ''
for ver in ('0.1.1', '0.1.0'):
    m = re.search(r'## Rust %s — (\S+)\n\n(.*?)(?=\n## |\Z)' % re.escape(ver), log, re.S)
    notes += '**Rust %s — %s**\n\n%s\n\n' % (ver, m.group(1), m.group(2).strip())
page = f'''# ricemath-ht-hx

{LANG}

{desc}

`ricemath-ht-hx` is the Rust crate of this library. It uses the effectiveness-NTU method and the log mean temperature difference (LMTD) method.

- `no_std`: disable the default `std` feature.
- No allocation.
- No unsafe code (`#![forbid(unsafe_code)]`).
- `f32` and `f64` through the sealed `Float` trait.
- Same bits on every platform: all transcendental math uses `libm`.
- One dependency: `libm`.

## Install

```sh
cargo add ricemath-ht-hx
```

Or add this line to the `[dependencies]` of your Cargo.toml:

```toml
ricemath-ht-hx = "0.1"
```

For `no_std`, set `default-features = false`:

```toml
ricemath-ht-hx = {{ version = "0.1", default-features = false }}
```

Supported versions and platforms:

- Rust 1.85 or later (edition 2024).
- Any platform that Rust supports, with or without the standard library.
- The crate gives the same bits on every platform.

Import the items that you use:

```rust
use ricemath_ht_hx::{{Arrangement, counterflow_effectiveness, rate}};
```

The same library is also in other languages:

- Rust: crates.io `ricemath-ht-hx`, releases 0.1.0 and 0.1.1 (both 2026-12-08).
- Python: PyPI `pyrmathhthx`, release 0.1.1 (2026-12-11).
- JavaScript and TypeScript: npm `@ricemath/ht-hx`, release 0.1.1 (2026-12-12).
- Go: no release yet, and `go get` does not work yet. Build from a checkout of the repository. In the `go/` folder, run `go build ./...` (see [docs/go.md]({BASE}docs/go.md)).
- C, Perl, MATLAB and Octave, and Excel: they are in the repository and in no package registry. Build the C library from a checkout with `cargo build --release -p ricemath-ht-hx-capi`. See [C]({BASE}docs/c-api.md), [Perl]({BASE}docs/perl.md), [MATLAB and Octave]({BASE}docs/matlab.md), [Excel add-in]({BASE}docs/excel.md) and [Excel XLL add-in]({BASE}docs/excel-xll.md).

## Quick start

This program calculates the heat duty and the outlet temperatures of a balanced counterflow exchanger.

```rust
{data['all'][-2][1]}
```

It prints this:

```text
{outs['quick_start_result']}
```

This program shows an error. NTU cannot be negative.

```rust
{data['all'][-1][1]}
```

It prints this:

```text
{outs['quick_start_error']}
```

## Functions

All 22 functions of the first table are at the crate root. Each returns `Result<_, Error>`.
The crate has no units. The table uses W, W/K and degrees C or K as a consistent example.
Use one unit for all temperatures. Use one consistent unit system for heat rates and conductances.
A temperature difference in K has the same value as a difference in degrees C.

`Cmin` and `Cmax` are the smaller and the larger heat capacity rate (`m cp`).
`NTU = UA / Cmin`, `Cr = Cmin / Cmax`, and `eps = Q / (Cmin (Th,in - Tc,in))`.
For a correction factor, P is the temperature change of one stream divided by the inlet temperature difference.
R is the capacity rate of that stream divided by the capacity rate of the other stream. R can be more than 1.
NTU, Cr, eps, P, R and F are dimensionless.

{table}

More functions are in modules of the crate, and the `Float` trait has methods:

{other_list}

**What you can calculate**

{guide}

{plate}

The [guide index and “Which function do I need?” map]({BASE}docs/guide/index.md) helps you choose a calculation.
The [API source]({BASE}src/lib.rs) has the full documentation.

Each section below documents `f32` and `f64` together: the type `T` is one of them.

{sections}
## Errors

Every function returns the non-exhaustive `Error` enum. The functions check the inputs in argument order.

- `InvalidInput {{ name, reason }}`: NaN, infinity or an input outside its domain. NTU must be nonnegative. Cr and eps must be in [0, 1]. Both-unmixed crossflow also requires NTU <= 1e6. The number of shell passes must be at least 1.
- `NoValue {{ reason }}`: the inputs are valid, but no finite result exists. An inverse rejects an effectiveness that it cannot reach or an infinite-NTU boundary. LMTD from four temperatures rejects end differences that are not positive. A correction factor rejects P at or above its limit. A result that overflows also gives this error.
- `NoConvergence {{ reason }}`: an iterative inverse does not meet its stopping rule within its iteration limit.

For the direct log mean, both end differences must be finite and positive. If not, the function returns `InvalidInput`.
For a correction factor, P must be in [0, 1], and R must be finite and nonnegative.
For rating, the inlet temperatures must be finite, with hot >= cold. The capacity rates must be finite and positive. UA must be finite and nonnegative. Errors of the arrangement pass through.
The [specifications]({BASE}spec/) give the domain of each function. [The error type]({BASE}src/error.rs) gives the error details.

## Number types

The sealed `Float` trait supports `f32` and `f64`. Select the type with an input suffix, for example `1.0_f32` or `1.0_f64`.
The doc of each function gives its f32 rule. Most functions calculate in the number type of the caller.
Near `Cr * w = 1`, `crossflow_cmin_mixed_ntu` (and `ntu` and `size_ua` for `CminMixed`) calculates in `f64` and rounds once to `f32`.

## Accuracy

The test data have 44 entries: 22 functions, each for `f64` and `f32`.
They hold 3,107 `f64` cases (318 error cases, 2,734 cases that compare with numpy and scipy values) and 3,017 `f32` cases (328 error cases, 2,638 such cases).
Reference values come from mpmath at 70 digits. Independent calculations check these values where they are available.
Separate tests check bounds, limits, inverse round trips and energy balance.
The largest error is 16.5 times the machine epsilon scale of its case. It is not a relative error in percent. Each case sets its own tolerance factor.
These numbers are test checks, not a universal accuracy bound. No comparison with printed tables or with an independent heat-exchanger package was made.
The [validation report]({BASE}docs/validation-report.json) has the details.

## Sources

The formulas are the usual textbook relations: the effectiveness-NTU relations, the energy balance of two streams, the shell-and-tube relations and the log mean temperature difference.
The code is new. No code of another library was copied.
The book by R. K. Shah and D. P. Sekulic, *Fundamentals of Heat Exchanger Design*, names these relations. No text or table of it was read for this crate.
Reference values come from mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 (all BSD-3-Clause). Only their documentation was read.
[PROVENANCE.md]({BASE}PROVENANCE.md) has the details, the citation table and the read state of each source. [NOTICE]({BASE}NOTICE) lists third-party material, including the `libm` dependency.

## Release notes

{notes}[The full CHANGELOG.md]({BASE}CHANGELOG.md) has the notes of all languages.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).

{FOOT}
'''
(R/'README.md').write_text(page)

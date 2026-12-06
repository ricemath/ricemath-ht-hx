# Expansion after release 0.1

This is a proposal for BUILD-2 (`ricemath-ht-hx`), not a change to PLAN.md or an approved work packet.
The scope is constant-property, two-stream exchangers; the existing unit-neutral, allocation-free,
`no_std`, `libm`-only rules remain. Each implementation task must fit 40 minutes of writing;
split at a useful boundary and assign dependent validation and binding rows.

## Evidence and limits

Inputs read: PLAN.md (scope, adjustments, C1–C11 and routes), PROVENANCE.md,
docs/sverif/dod.md, src/lib.rs exports, public function declarations and the existing spec fields.
The existing 16 specs include APIs beyond the root re-exports. In particular, sizing, P/R from
temperatures, corrected mean difference, series units, profiles, an approximation and the rising-branch
both-mixed inverse already exist. They are not new expansion candidates.
`rating::ntu` and `rating::size_ua` exclude both-mixed; `correction::correction_factor` also excludes it.
PLAN.md's blanket exclusions of an inverse dispatcher and crossflow F are therefore stale;
its ambiguity warning for both-mixed remains relevant. Root re-export coverage is release verification,
not a new mathematical function in this proposal.

SKIPPED: downloading upstream modules and reading their names/docstrings; this run prohibits network.
SKIPPED: Shah and Sekulic text and printed tables; not supplied among the repository inputs.
No download was attempted. `ht` has no pinned version or licence-check record in the provenance table;
its MIT label in PLAN.md is not a verified source approval. No `ht` source, neighbouring module,
GPL/LGPL code, Numerical Recipes or Boost was read. No new external source is claimed as read.
Thus this is a repository-grounded shortlist, not an exhaustive upstream inventory.
Source-dependent rows below require an approved provenance entry and a direct reading before authoring.
No reference values, coefficients, property data or fouling table entries are supplied here.

Source shorthand: **R** means a new derivation from the named repository spec/PLAN.md topic, under this
project's MIT OR Apache-2.0 licence; it claims no upstream code reuse. **B** means Shah, R. K. and
Sekulic, D. P., *Fundamentals of Heat Exchanger Design*, as published: copyrighted book, cite without
copying text; `read: none`, locator `missing`. B is a research lead, not verification of a formula.
Oracle tools already approved: mpmath 1.3.0 (BSD-3-Clause), numpy 2.3.5 (BSD-3-Clause),
scipy 1.16.3 (BSD-3-Clause; only the documented approved functions). O is independent 70-digit
mathematics; X is independently written float64 mathematics; P is identities and limits, not an oracle.
Every implemented public function needs O, X and P, even where the table only outlines the route.
Fixture creation must be a separate authorized generator row; implementation rows cannot edit fixtures.

## Candidates

All signature sketches are generic over `T: Float`, and `A` below denotes the existing `Arrangement`
type (written out in drafts). New record types are avoided. Proposed destinations outside BUILD-2
are topic descriptions only: no catalog identifier was available for those shelves.
Sizes count medium rows, not functions alone: **core 1–2** includes a spec, independent oracle and
generated f32/f64 fixtures, divided into authorized row scopes. **B+5** adds one medium row each for
C, wasm, Go pure/cgo, ctypes and pyo3: total core + 5; those are minimum budgets, not completed work.
Pyo3 is a future surface, not present in the done-bar surface inventory; confirm its repository first.
If the release done bar includes further bindings, budget them separately before approving a packet.
Each validation test must finish under one minute; no whole-board read or Petri change is authorized.

| ID / kind | Name and Rust signature sketch | User reason and its source | Source / licence | Oracle route | Size | Needs / owner / exclusion decision |
|---|---|---|---|---|---|---|
| C1 Convenience | `rate_from_mass_flows<T: Float>(a: A, th: T, tc: T, mh: T, cph: T, mc: T, cpc: T, ua: T) -> Result<Rating<T>, Error>` | Users measuring mass flow and specific heat can avoid forming capacity rates themselves; frequent use derived from spec/rating.yaml. | R: rating energy balance, PLAN.md C2; no upstream claim. | O independent balances with C=m cp; X float64 balances; P capacity-rate equivalence and units scaling. | core 1–2; B+5 | Constant cp only; define product overflow and argument precedence; BUILD-2; no new tool or crate. |
| C2 Convenience | `size_area<T: Float>(a: A, th: T, tc: T, ch: T, cc: T, duty: T, u: T) -> Result<T, Error>` | Designers know an overall U and need area from duty; frequent sizing use, spec/sizing.yaml and PLAN.md C2. | R: UA identity and existing sizing spec. | O independent inverse then A=UA/U; X float64 inverse; P U-area scaling and rating round trip. | core 1–2; B+5 | Specify U and area unit pairing, zero-duty policy and range errors; BUILD-2; no new tool or crate. |
| C3 Convenience | `temperature_effectiveness<T: Float>(a: A, ntu_this: T, r: T) -> Result<T, Error>` | A stream-based P/NTU interface saves capacity-order conversions; PLAN.md adjustment 3 explicitly describes this alternative normalization. | R: PLAN.md adjustment 3 and spec/rating.yaml. | O normalized stream balances; X independent float64 mapping; P swap normalization and R=1 continuity. | core 1–2; B+5 | Previously omitted as redundant: still algebraically redundant, but useful for R>1 callers; BUILD-2; settle naming and overflow policy. |
| C4 Convenience | `size_ua_for_cold_outlet<T: Float>(a: A, th: T, tc: T, tc_out: T, ch: T, cc: T) -> Result<T, Error>` | Controls and selection workflows specify an outlet rather than duty; frequent use from spec/rating.yaml balances and spec/sizing.yaml. | R: Q=Ccold(Tcold,out-Tcold,in). | O independent target-temperature inverse; X float64 inverse; P recovered outlet and zero-rise limit. | core 1–2; B+5 | Reject unreachable targets and both-mixed consistently with sizing; BUILD-2; no new tool or crate. |
| C5 Convenience | `rate_batch<T: Float>(a: A, th: &[T], tc: &[T], ch: &[T], cc: &[T], ua: &[T], out: &mut [Rating<T>]) -> Result<(), Error>` | Repeated operating points can share input validation and caller-owned output storage; frequent use of spec/rating.yaml, not measured demand. | R: scalar rating contract. | O independent per-element balances; X float64 arrays; P scalar equivalence and empty input. | core 2; B+5 (batch ABI may need more) | Decide length mismatch, partial-write policy and per-item errors; no allocation; BUILD-2; ABI research, no new dependency. |
| S1 Sibling | `crossflow_both_mixed_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error>` | Extend the general F interface to its one excluded arrangement; spec/correction_any.yaml and spec/both_mixed_inverse.yaml. | R: F ratio and restricted inverse; B as unread topic lead. | O rising-branch high-precision root; X brentq on independently found bracket; P stream swap and peak approach. | core 2; B+5 | PLAN.md excluded crossflow F: mostly superseded; branch ambiguity still holds here. Decide rising branch only versus explicit branch API; BUILD-2; no new crate. |
| S2 Sibling | `tema_e_odd_effectiveness<T: Float>(ntu: T, cr: T, tube_passes: u32) -> Result<T, Error>` | Cover E shells with odd tube passes that the current even-pass shell model excludes; PLAN.md later list. | B: unread copyrighted book; exact relation and locator must be read first. | O independent pass-balance model; X independent float64 model; P one-pass reductions and balances after research. | core at least 2; B+5; split by pass topology | Excluded from 0.1 scope: still holds; specify supported odd passes and mixing. BUILD-2; source research and oracle authorization needed. |
| S3 Sibling | `tema_f_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>` | Add a named F-shell configuration instead of approximating it as an E shell; PLAN.md later list. | B: unread book; relation and licence-use review pending. | O independent stream/pass balances; X float64 model; P topology limits and energy balance after research. | core at least 2; B+5 | Later-scope exclusion still holds. BUILD-2; freeze topology, leakage assumptions and finite-NTU range first; no upstream implementation assumed. |
| S4 Sibling | `tema_other_effectiveness<T: Float>(shell: TemaShell, ntu: T, cr: T) -> Result<T, Error>` | Users need G/H/J/X geometries named in PLAN.md rather than silently selecting an E-shell formula. | B: unread book, each geometry needs a read locator. | O independent balances per geometry; X separately derived float64; P geometry-specific limiting cases. | core 1–2 per geometry; B+5 per accepted geometry | G/H/J/X remain later scope. BUILD-2; approve new enum, pass counts and separate tasks; do not presume one shared formula. |
| S5 Sibling | `shell_side_coefficient<T: Float>(re: T, pr: T, k: T, diameter: T, geometry: ShellGeometry<T>) -> Result<T, Error>` | Rating an actual shell requires shell-side film coefficients and correction inputs; Bell-Delaware topic in PLAN.md. | B: unread book; correlations, diagrams and any tabulated data each need terms review. | O high-precision correlation evaluation; X independent float64; P dimensions and validity boundaries after research. | research then multiple core rows; B+5 per function | Shell-side rating excluded: still holds. BUILD-2 owns exchanger corrections; generic convection belongs to proposed heat-transfer shelf (catalog ID unverified); define geometry and data rights. |
| S6 Sibling | `plate_nusselt<T: Float>(re: T, pr: T, chevron_angle: T) -> Result<T, Error>` | Estimate a chevron-plate film coefficient beyond current ideal counterflow rating; PLAN.md adjustment 1 and later list. | B topic lead only; choose a directly read correlation source and licence first. | O high-precision selected correlation; X independent float64; P regime joins and published range after research. | core 1–2 per correlation; B+5 | Plate correlations deferred: still holds; BUILD-2. Specify angle unit, geometry and correlation; pressure-drop companion requires its own row; coefficient/data terms need owner check. |
| S7 Sibling | `fouling_resistance(service: FoulingService) -> Result<f64, Error>` | Designers want service-specific allowances; PLAN.md later list names fouling tables/databases. | No approved dataset; B is only a topic lead, not permission to extract tables. | O/X reproduce licensed data conversion independently; P unit conversion and exact key coverage. | data/licence research then core 1–2; B+5 | Database exclusion still holds; proposed engineering-data shelf (catalog ID unverified), consumed explicitly by BUILD-2; owner must approve data terms and API before any table is copied. |
| A1 Adjacent | `overall_u_from_resistances<T: Float>(r_hot: T, r_wall: T, r_cold: T, r_fouling: T) -> Result<T, Error>` | Convert caller-supplied area-normalized resistances into U before sizing; frequent use derived from PLAN.md C2 and deferred fouling topic. | R: series-resistance derivation; B unread topic lead; no data table needed. | O high-precision resistance sum; X independent reciprocal; P monotonicity and resistance scaling. | core 1–2; B+5 | Proposed thermal-resistance shelf (catalog ID unverified), not automatically BUILD-2. Decide common reference area and ownership; libm only, no new crate dependency. |
| A2 Adjacent | `tube_pressure_drop<T: Float>(friction: T, length: T, diameter: T, density: T, velocity: T) -> Result<T, Error>` | Pump selection needs pressure loss as well as thermal duty; frequent exchanger-design use, inferred next to PLAN.md rating scope. | New physical-law research required; no approved pressure-drop reference or data; not claimed from an unread module. | O independent high-precision selected law; X float64; P dimensions and velocity scaling after research. | research then core 1–2; B+5 | Proposed fluid-flow shelf (catalog ID unverified), outside BUILD-2; choose Darcy/Fanning convention and exclusions, approve source; do not add a cross-crate dependency. |

## Drafts and boundaries

The four drafts below use exactly the field layout of spec/ with `status: proposed`.
Their row labels are proposal identifiers, not scheduled tasks. Fixture paths and Rust test names
are proposed future outputs, not files created by this task. Each validation clause is Given/When/Then
and names its future test. No tolerance or reference value is invented: a separate generator/mirror
row must measure bounds, include conditioning and generate f32 inputs before implementation starts.
C1–C4 use only existing relations and need no external formula research; C3 still requires a stable
conversion design. Each binding row must replay generated fixtures and cover named input errors.
All unselected research topics remain conditional, with the original exclusion reasons above.
Unit types, calculator pages, additional languages and platform coverage from PLAN.md's later list
are delivery work, not mathematical sibling functions, so they are not counted as candidates.

## Ranked decisions before work starts

1. **C2 — size_area** — [draft](proposed/size_area.yaml); agree U/area units, error names and generator authorization.
2. **C1 — rate_from_mass_flows** — [draft](proposed/rate_from_mass_flows.yaml); agree constant-cp scope and product-overflow errors.
3. **C4 — size_ua_for_cold_outlet** — [draft](proposed/size_ua_for_cold_outlet.yaml); agree argument order and unreachable-target semantics.
4. **C3 — temperature_effectiveness** — [draft](proposed/temperature_effectiveness.yaml); approve redundant normalization API and stable R>1 conversion.
5. **S1 — crossflow_both_mixed_correction_factor** — choose branch policy and prove limits before drafting an implementation packet.
6. **A1 — overall_u_from_resistances** — settle shelf ownership and reference area before adding any public API.
7. **C5 — rate_batch** — establish caller demand, partial-write policy and a portable binding contract.
8. **S6 — plate_nusselt** — approve/read one correlation and its terms, then fix geometry and validity range.
9. **S2 — tema_e_odd_effectiveness** — select a pass topology and directly read its equations.
10. **S3 — tema_f_effectiveness** — read a source and decide which idealized F-shell model is wanted.
11. **S4 — tema_other_effectiveness** — choose the first of G/H/J/X; split research and implementation by geometry.
12. **A2 — tube_pressure_drop** — assign the fluid-flow owner and approve a source and friction convention.
13. **S5 — shell_side_coefficient** — resolve geometry/data rights and split Bell-Delaware work into bounded rows.
14. **S7 — fouling_resistance** — approve dataset terms and engineering-data ownership before specifying a lookup API.

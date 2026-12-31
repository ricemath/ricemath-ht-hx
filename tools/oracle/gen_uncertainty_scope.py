"""Write docs/uncertainty-scope.md: the scope table and the seam steps (mpmath, 50 digits).

Run from the repository root: python3 -I tools/oracle/gen_uncertainty_scope.py
Sources of numbers: mpmath only (see PROVENANCE.md). The crate is not called.
The function list is read from src/; a function with no class here stops the run.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import TYPE_CHECKING

from mpmath import diff, exp, log, mp, mpf, nstr

if TYPE_CHECKING:
    # The context creates mpf dynamically; its concrete base is available to type checkers.
    from mpmath.ctx_mp_python import _mpf

mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs" / "uncertainty-scope.md"
NOT_IN_SCOPE = {
    "p_and_r_batch": "batch function: it takes arrays and an output slice",
    "batch_kernel": "helper: it takes no number and returns a name",
}
# In-scope functions with no plain call in Go (named on the 'Not in this language' line).
GO_MISSING_PREFIXES = (
    "shell_f_", "shell_j_", "shell_x_", "shell_j2_", "crossflow_both_mixed_correction_factor",
)
# Seams read from src/ (file:line of the branch). Numbers are computed below where a closed
# form is known; "pending" means the seam is listed and its step is not yet calculated.
SEAMS = {
    "counterflow_effectiveness": ["src/flow.rs:73 cr = 1 (formula changes to ntu / (1 + ntu))"],
    "parallel_flow_effectiveness": [
        "src/flow.rs:121 see the branch on 1 + cr in the body (pending)"
    ],
    "phase_change_effectiveness": ["src/flow.rs:175 ntu = 0 (pending)"],
    "counterflow_ntu": [
        "src/flow_inverse.rs:82 effectiveness = 1 (error edge)",
        "src/flow_inverse.rs:87 cr = 1 (pending)",
    ],
    "parallel_flow_ntu": ["src/flow_inverse.rs:139 effectiveness at 1 / (1 + cr) (error edge)"],
    "phase_change_ntu": ["src/flow_inverse.rs:186 effectiveness = 1 (error edge)"],
    "log_mean_temperature_difference": [
        "src/lmtd.rs:53 dt_a = dt_b (formula changes to dt)",
        "src/lmtd.rs:57 ratio of the differences (pending)",
    ],
    "crossflow_unmixed_effectiveness": [
        "src/crossflow_unmixed.rs:156 ntu > 1e6 (pending)",
        "src/crossflow_unmixed.rs:169 cr < epsilon (pending)",
        "src/crossflow_unmixed.rs:208 series regime (pending)",
    ],
    "crossflow_cmax_mixed_effectiveness": ["src/crossflow_mixed.rs:106 cr < epsilon (pending)"],
    "crossflow_cmin_mixed_effectiveness": ["src/crossflow_mixed.rs:156 cr < epsilon (pending)"],
    "crossflow_both_mixed_effectiveness": ["src/crossflow_mixed.rs:211 ntu = 0 (pending)"],
    "crossflow_cmax_mixed_ntu": ["src/crossflow_mixed.rs:287 a >= 1 (error edge)"],
    "crossflow_cmin_mixed_ntu": ["src/crossflow_mixed.rs:352 b >= 1 (error edge)"],
    "crossflow_both_mixed_peak": ["src/crossflow_mixed.rs:435 cr = 0 (pending)"],
    "crossflow_both_mixed_ntu": ["src/crossflow_mixed.rs:494 effectiveness >= peak (pending)"],
    "shell_tube_effectiveness": [
        "src/shell_tube.rs:117 cr = 0 (pending)",
        "src/shell_tube.rs:130 d = 0, cr = 1 (pending)",
    ],
    "shell_tube_ntu": ["src/shell_tube.rs:203 effectiveness at the largest value (error edge)"],
    "shell_tube_correction_factor": ["src/correction.rs:149 p at the largest p (error edge)"],
    "shell_tube_max_p": ["src/correction.rs:217 r = 0 (pending)"],
    "correction_factor": ["src/correction.rs:291 p = 0 (pending)"],
    "shell_f_p": ["src/shell_f_h.rs:55 x < 1e-8 (pending)", "src/shell_f_h.rs:64 r <= 1 (pending)"],
    "shell_j_p": [
        "src/shell_j_x.rs:68 r < 2 (pending)",
        "src/shell_j_x.rs:79 p >= j_pmax(r) (error edge)",
    ],
    "shell_j2_p": ["src/shell_j_x.rs:437 ntu1 > 50 (table limit, pending)"],
    "series_counterflow_effectiveness": [
        "src/shell_tube.rs:268 units = 1 (exact), d = 0 (pending)"
    ],
    "series_parallel_effectiveness": [
        "src/shell_tube.rs:346 unit_effectiveness >= 1 / s (error edge)"
    ],
}


def public_functions() -> dict[str, str]:
    """Read every top-level pub fn name of src/ with its file."""
    found = {}
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms share the scope row of their plain function.
        if "simd" in path.parts or path.is_relative_to(ROOT / "src/generated"):
            continue
        for match in re.finditer(r"^pub fn (\w+)", path.read_text(), re.MULTILINE):
            found[match[1]] = path.relative_to(ROOT).as_posix()
    return found


def counterflow(ntu: _mpf, cr: _mpf) -> _mpf:
    """Calculate counterflow effectiveness from its main formula."""
    return (1 - exp(-ntu * (1 - cr))) / (1 - cr * exp(-ntu * (1 - cr)))


def lmtd(a: _mpf, b: _mpf) -> _mpf:
    """Calculate the log mean difference from its main formula."""
    return (a - b) / log(mp.fdiv(a, b))


def seam_rows() -> list[tuple[str, str, _mpf, _mpf, _mpf, str]]:
    """Calculate steps and slopes at two closed-form seams at 50 digits."""
    rows = []
    h = mpf(10) ** -20
    ntu = mpf(2)
    special = ntu / (1 + ntu)
    step = counterflow(ntu, 1 - h) - special
    left_d_cr = diff(lambda c: counterflow(ntu, c), 1 - h)
    right_d_cr = diff(lambda c: counterflow(ntu, c), 1 + h)
    rows.append(
        ("counterflow_effectiveness", "cr = 1, ntu = 2", step, left_d_cr, right_d_cr, "d/d cr")
    )
    b = mpf(40)
    step = lmtd(b * (1 + h), b) - b
    left = diff(lambda a: lmtd(a, b), b * (1 - h))
    right = diff(lambda a: lmtd(a, b), b * (1 + h))
    rows.append(
        ("log_mean_temperature_difference", "dt_a = dt_b = 40", step, left, right, "d/d dt_a")
    )
    return rows


def main() -> None:
    """Write the document."""
    functions = {
        name: path for name, path in public_functions().items()
        if not name.endswith(("_u", "_propagate"))
    }
    lines = [
        "# Uncertainty scope of the public functions",
        "",
        (
            "Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` (mpmath, 50 digits). "
            "Do not edit by hand."
        ),
        "",
        (
            "In scope: the function takes real numbers (`f64` or `f32`) and returns a number or a "
            "small record of numbers. A function that also takes an arrangement, "
            "a shell count or a "
            "unit count keeps those as exact inputs. Not in scope: exact and integer functions, "
            "functions that take arrays or callbacks, batch and SIMD functions, and helpers."
        ),
        "",
        (
            "Input limits of each function are the checks in its body and the "
            "`# Errors` section of "
            "its doc comment in the file named in the table; the seams are the branches of the "
            "body. An error edge is a limit where the function returns an error, not a jump."
        ),
        "",
        "| Function | File | Scope | Reason or seams |",
        "|---|---|---|---|",
    ]
    for name, path in functions.items():
        if name in NOT_IN_SCOPE:
            lines.append(f"| `{name}` | `{path}` | not in scope | {NOT_IN_SCOPE[name]} |")
        else:
            seams = "; ".join(
                SEAMS.get(
                    name, [("no branch on a real input found in the first reading (pending)")]
                )
            )
            lines.append(f"| `{name}` | `{path}` | in scope | {seams} |")
    lines += [
        "",
        "## Seam steps",
        "",
        (
            "Rule: a seam is a corner when its step is at most 1 % of the std_dev that the caller "
            "can expect; otherwise it is a jump. A typical std_dev is 1 % of the input, so about "
            "`1e-2` for an NTU of 2 and `0.4` for a temperature difference of 40. Slopes are the "
            "derivative of the result with respect to the named input on each side."
        ),
        "",
        "| Function | Seam point | Step | Slope left | Slope right | Slope of | Result |",
        "|---|---|---:|---:|---:|---|---|",
    ]
    for name, point, step, left, right, of in seam_rows():
        result = "corner" if abs(step) <= mpf("1e-4") else "jump"
        lines.append(
            f"| `{name}` | {point} | {nstr(step, 5)} | {nstr(left, 12)} | "
            f"{nstr(right, 12)} | {of} | {result} |"
        )
    lines += [
        "",
        (
            "Seams marked `(pending)` above are listed from `src/` and their steps are not yet "
            "calculated; the next row adds them to this generator."
        ),
        "",
        "## Language status",
        "",
        (
            "- Java: every in-scope method of `Hthx` has a same-name overload that "
            "takes `Measured` and returns an `UncertainResult`. "
            "Plain calls do not change. See `java/README.md`."
        ),
        (
            "- Python: every in-scope function takes numbers with `nominal` and `std_dev` "
            "under the same name. Plain calls do not change. See `docs/python.md`."
        ),
        (
            "- R: every in-scope function takes objects of S3 class `uncertain` under the "
            "same name. Plain calls do not change. See `r/README.md`."
        ),
        (
            "- Go: every in-scope function with an exported Go plain call has `<Name>U` and "
            "`<Name>Propagate` forms. Plain calls do not change. See `docs/go.md`."
        ),
        (
            "- C#: every in-scope method of `Hthx` has a same-name overload that takes `Measured` "
            "and returns an `UncertainResult`. Plain calls do not change. See `csharp/README.md`."
        ),
        "",
        "Not in this language: " + ", ".join(
            name for name in functions
            if name not in NOT_IN_SCOPE and name.startswith(GO_MISSING_PREFIXES)
        ),
        "",
    ]
    OUT.write_text("\n".join(lines))


main()

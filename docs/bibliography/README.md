# Register of sources and methods

Every public function shows where its method comes from and how it works inside. The statement must be true, so a gap stays
visible until it is closed. `python3 -I tools/bibliography.py --check` (a step of `tools/gate.sh`) checks the files below;
`--write` makes the generated files (`works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc and a
`**Sources:**` line in `docs/pages/functions.md`). `works.bib` and the page are not in git: `--check` writes them and does not compare them. The modules that the check covers are the `SCOPE`
list in the tool; a row that documents more modules adds them there.

## works.toml

One table for each work, `[brent1973]` (first author and year): `kind` (paper, book, standard, report, dataset, web, code),
`authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`;
`checked` = where the data were checked and the date, or "no". Use only works that the owner decision of 2026-12-25 in `AGENTS.md` allows.

## functions.toml

One table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type.
Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
`read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`. `role` is formula, algorithm, constants,
range or see-also. `kind` is published, textbook, derived (this repository derives it), definition, algorithm, constants, or
same-as (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).

## docs/methods/<module>.md

A section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code
does (branches, series, iteration, stop rule), the valid range and errors, and the derivation or the source. A section of a
`derived` function has a line that starts with `Derivation:`; one of a `definition` function has a line that starts with `Definition:`.

## Gap list

`docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
`docs/bibliography/first-gaps.txt`: the names at the start; it only gets shorter.

A function is complete when it is: definition or derived, with the definition or a full derivation from stated starting
equations in its section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function.
Fitted coefficients cannot be derived. A work that nobody read has `read: none` and `locator: "missing"`.
A spec citation of a publication has `work: <key>`; its `read` may not say more than the register.

## Tests

`node --test tests/bibliography/bibliography.test.mjs` proves each failure of `--check` on a small sample.

# Bibliography register

Every public function shows where its method comes from and how it works inside. A gap stays visible until it is closed.

## Files

- `works.toml`: one table for each work, such as `[joldes2017]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; and `checked`: where the publication data were checked and the date, or "no". `checked` does not tell that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. `["Type::*"]` covers the plain accessors of a type that have no entry of their own.
  - `kind`: published, textbook, derived, definition, algorithm, constants or same-as. A same-as entry (a bulk, `_u`, `_into` or typed form) has `of` = the plain function and no refs.
  - `method`: `docs/methods/<module>.md#<heading>`. The anchor is the heading in lower case, with spaces as `-`. A function has a section named `Type name` for a method.
  - `refs`: a list of `{work, locator, read, via, role}`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also. A work that nobody read has `read = "none"` and `locator = "missing"`.
  - `note`: a difference between a given fact and the code, or a remark.
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt` (here): the names that the gap list had at the start. It only gets shorter.
- `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc and the Sources lines of `docs/pages/functions.md` and the counts in `README.md` are generated. Do not edit them by hand.

## When a function is complete

- Its kind is definition or derived, and its section has the word **Definition** or **Derivation** with the definition or a full derivation from stated starting equations. A fitted coefficient cannot be derived.
- Or it has at least one ref with a locator and `read` direct or via.
- Or it is same-as a complete function.

## Commands

- `python3 -I tools/bibliography.py --write` makes the generated files.
- `python3 -I tools/bibliography.py --check` fails, with the name and what to write, when a public function has no entry and is not in the gap list; a complete function is in the gap list; an incomplete function is not; a gap name is not in `first-gaps.txt`; a name does not exist in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no locator; a spec citation with a `work` key says more than the register; or a generated file differs from what `--write` gives.
- `--root DIR` works on another tree. The tests in `tests/bibliography/` use it on small samples.

## Sources

The rule of `AGENTS.md`, section 1, applies: use only public papers, government publications and open source works with a licence that fits MIT OR Apache-2.0. A function whose only named source is a paid standard stays in the gap list. In this repository no function names a paid standard.

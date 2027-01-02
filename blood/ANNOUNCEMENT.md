Status: draft for the owner. Not posted.

# Announcement draft for the Blood package

Nothing in this file was posted, sent or submitted. No account was made. No issue, discussion or pull request was opened.

Before a post, the owner checks:

- The repository is public.
- The tag or commit of the install line exists. Replace `FULL_COMMIT_SHA` with that tag or commit (`TAG-OR-COMMIT`). No tag or release of this package exists in `git tag -l` at the head of this run.
- The rules of the venue were read again on the day of the post.
- The Blood version of the text is still the tested one (Blood 0.0.25).

## Venues

The run had no web access. No venue page was read in this run. Every venue below is marked `not read in this run`. No link and no rule below comes from memory.

The compiler and this repository state the following facts about where Blood users read about packages:

- `blood guide packages` (run in this run) describes the package rules only. It names no news venue.
- `blood/README.md` names no news venue, no forum and no chat.

Venues to read before a post. The owner or a later run must read each page and fill in the fields below.

### Venue 1: the Blood project README

- Name: the README of the Blood project.
- Link: not read in this run.
- What it is: the project front page. It may name other places.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date read: not read in this run.

### Venue 2: the Blood project contribution rules

- Name: the contribution rules of the Blood project.
- Link: not read in this run.
- What it is: rules for contributions to the project.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted: not read in this run.
- Date read: not read in this run.

### Venue 3: the Blood project discussions

- Name: the discussion board of the Blood project.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted: not read in this run.
- Date read: not read in this run.

### Venue 4: the list of packages or the chat or forum links

- Name: any list of Blood packages, and any chat or forum that the Blood project names.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted: not read in this run.
- Date read: not read in this run.

A general place for news of programming languages is not named here. Add one only when a page of the Blood project names it.

## Short text (at most 280 characters)

ricemath_xprec_fft for Blood: Fourier transforms, convolution and deconvolution with about 32 decimal digits. Native Blood, no C code. Tested with Blood 0.0.25. Blood is pre-alpha, and this package is young. MIT or Apache-2.0.

## Text of one paragraph

ricemath_xprec_fft is a library for Blood. It gives Fourier transforms, convolution and circular deconvolution with about 32 decimal digits, which is twice the digits of an f64. It is a native Blood package. It has `caps: []` and no C code. Each ported function gives the same bits as the Rust library in the tests of the repository. The Blood package has 32 public functions in its source files. Four entries of the chirp z-transform are not in this language yet. The package is tested with Blood 0.0.25 only. Blood is pre-alpha, so it changes often, and this package is young. The licence is MIT or Apache-2.0, at your option. To add the package, run `blood pkg add https://github.com/ricemath/ricemath-xprec-fft.git --rev FULL_COMMIT_SHA --path blood/xprec_fft`, then run `blood pkg lock`. Report a fault in the issue tracker of the repository.

## Long text

Title: ricemath_xprec_fft: about 32 digits of Fourier transform in Blood

ricemath_xprec_fft is a library for Blood. It gives Fourier transforms, convolution and circular deconvolution. The numbers have about 32 decimal digits. That is twice the digits of an f64.

The package is native Blood. It calls no C library and no Rust library. Its manifest has `caps: []`, so it asks for no host access. The source has no C code.

Each ported function gives the same bits as the Rust library. The repository tests check this. The check runs in the gate of the repository.

Not every function is ported. The chirp z-transform is not in this language yet. Its scratch length, its unit-scaled form and its single-precision form are also missing. Some number forms are missing too. The README lists them.

The package is tested with Blood 0.0.25 only. Blood is pre-alpha. It changes often and is not for production use. This package is young, so expect changes.

The licence is MIT or Apache-2.0, at your option.

To add the package, use this line, then run `blood pkg lock`:

blood pkg add https://github.com/ricemath/ricemath-xprec-fft.git --rev FULL_COMMIT_SHA --path blood/xprec_fft

Replace `FULL_COMMIT_SHA` with `TAG-OR-COMMIT` once that tag or commit exists.

To report a fault, open an issue in the repository of the package.

## Proof list

Each statement and number names the file that proves it, at the head of this run.

- Native Blood package, `caps: []`, no C code: `blood/xprec_fft/package.blood` (line 1: `caps: []`; no `ffi` or `deps`). Check: `python3 -I tools/check_blood.py`.
- About 32 decimal digits, twice the digits of an f64: `blood/README.md` line 7.
- Same bits as the Rust library in the tests: `tools/gate.d/77-step-3.sh` (the bit replay step) and `tools/check_blood.py`.
- 32 public functions in the source files: `grep -hE "^pub fn " blood/xprec_fft/{double,error,fourier,math_hypot,products,turn,unfold,wide}.blood | wc -l` gives 32.
- Four not ported (chirp z-transform entries): `blood/README.md` line under `## Not in this language`; `blood/xprec_fft/products.blood` lines 4 to 7.
- Tested with Blood 0.0.25 only, and Blood is pre-alpha: `blood/README.md` line 5; `workspace.blood` pins `toolchain: "0.0.25"`.
- Package is young: `blood/README.md` section `## Release notes` (version 0.1.0); `blood/xprec_fft/package.blood` (`version: "0.1.0"`).
- Licence MIT or Apache-2.0: `LICENSE-MIT`, `LICENSE-APACHE`, `blood/README.md` section `## Licence`.
- Install line: `blood/README.md` section `## Install`; `blood pkg lock` and `--path blood/xprec_fft` are in the same section.
- Fault report place: not yet proven. The owner must name the place. No file in this run states it for this package.
- No tag or release named: `git tag -l` shows only `py-v0.1.0`. The text names none.

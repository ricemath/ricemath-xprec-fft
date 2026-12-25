# First release: the steps of the owner

Nothing here runs by itself. The owner does each step. The files of the workflows are in `.github/workflows/`.
No workflow keeps a secret. Each tag below starts one workflow.

## Before any registry

1. Run `tools/gate.sh`. Its last line must be `GATE GREEN`.
2. Choose the version. It is the same in `Cargo.toml`, `capi/Cargo.toml`, `wasm/Cargo.toml` and `wasm/js/package.json`. The gate checks the package against `Cargo.toml`.
3. Update `CHANGELOG.md` and `go/CHANGELOG.md`.
4. Merge to the base branch. Make each tag on the merge commit.

## crates.io

- Tag: `v<version>`, for example `v0.1.0`. The workflow is `release.yml`.
1. On crates.io, add a trusted publisher for the crate `ricemath-xprec-fft`: repository `ricemath/ricemath-xprec-fft`, workflow `release.yml`, environment `crates-io`. For a crate name that does not exist yet, the first upload needs a token of the owner once. Make it by hand and do not store it in the repository.
2. On GitHub, make the environment `crates-io`.
3. `Cargo.toml` has no `publish = false` line (removed for 0.1.0).
4. Push the tag `v<version>`. The job `check` tests and packages. The job `publish-crate` publishes. It does nothing when the version is already on crates.io.
- Check: `https://crates.io/crates/ricemath-xprec-fft` shows the version, and `cargo add ricemath-xprec-fft@<version>` in an empty project builds.

## PyPI

- Tag: `py-v<version>`, for example `py-v0.1.0`. The workflow is `wheels.yml`. It also starts by hand, but the job `publish` runs only for the tag.
1. On pypi.org, add a trusted publisher for the project `pyrmathxprecfft`: repository `ricemath/ricemath-xprec-fft`, workflow `wheels.yml`, environment `pypi`.
2. On GitHub, make the environment `pypi`.
3. Push the tag `py-v<version>`. The job `platform-wheels` builds the wheels. The job `publish` uploads them.

## npm

- Tag: `npm-v<version>`, for example `npm-v0.1.0`. The workflow is `npm.yml`.
1. On npmjs.com, add a trusted publisher for the package `@ricemath/xprec-fft`: repository `ricemath/ricemath-xprec-fft`, workflow `npm.yml`, environment `npm`. The scope `@ricemath` must belong to the owner.
2. On GitHub, make the environment `npm`.
3. Remove the line `"private": true` from `wasm/js/package.json`. The version stays equal to `Cargo.toml`.
4. Optional dry run: start the workflow `npm` by hand. It builds, tests and runs `npm publish --dry-run`.
5. Push the tag `npm-v<version>`.
- Check: `npm view @ricemath/xprec-fft version` shows the version. In an empty folder, `npm install @ricemath/xprec-fft` and `node --input-type=module -e "import('@ricemath/xprec-fft')"` work.

## CPAN

- Tag: `perl-v<version>`, for example `perl-v0.1.0`. The workflow is `cpan.yml`.
- PAUSE has no login without a stored password, so the workflow does not upload.
1. Have a PAUSE account that may upload the namespace `Math::RiceMath`.
2. Optional dry run: start the workflow `CPAN` by hand. It builds and tests the distribution.
3. Push the tag `perl-v<version>`. The workflow builds `Math-RiceMath-XprecFft-<version>.tar.gz`, checks the tag against it and checks that MetaCPAN has no such release. The tarball is the artifact `perl-dist`.
4. Download the artifact. Upload the tarball at https://pause.perl.org/ (or with `cpan-upload` on your own machine).
- Check: `https://metacpan.org/release/Math-RiceMath-XprecFft` shows the version, and `cpanm Math::RiceMath::XprecFft` installs it (it needs the C library, see `docs/perl.md`).

## Go

- Tag: `go/v<version>`, for example `go/v0.1.0`. The module is in the folder `go/`, so the tag has that prefix. There is no workflow: the Go proxy reads the tag.
1. The module path is `ricemath.com/xprec-fft`. The web server of `ricemath.com` must answer `https://ricemath.com/xprec-fft?go-get=1` with a `go-import` meta tag that names the repository `https://github.com/ricemath/ricemath-xprec-fft` and the sub-directory `go`. Make that page first.
2. Check that `go/LICENSE-MIT`, `go/LICENSE-APACHE` and `go/NOTICE` equal the files of the root (the Go test `TestLicenceFilesEqualTheRoot` does it).
3. Push the tag `go/v<version>`.
- Check: `GOPROXY=https://proxy.golang.org go list -m ricemath.com/xprec-fft@v<version>` prints the version, and https://pkg.go.dev/ricemath.com/xprec-fft shows the module with its licences.

## After all registries

Add the install lines to `README.md`. Do not move a tag after it is pushed.

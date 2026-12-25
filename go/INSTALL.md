# Install the Go module

The module path is `ricemath.com/xprec-fft`. The package is `xprecfft`. It needs Go 1.24 or newer. It uses the standard library only.

After the first release:

```text
go get ricemath.com/xprec-fft@latest
```

Before the first release, use a clone and a `replace` line in your `go.mod`:

```text
require ricemath.com/xprec-fft v0.1.0
replace ricemath.com/xprec-fft => ../ricemath-xprec-fft/go
```

See `docs/go.md` for the functions and `docs/release-first.md` for the steps of a release.

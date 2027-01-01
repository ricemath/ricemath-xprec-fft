# Native hypot replay

The Rust example writes expected values to a transient text table.
It calls the locked libm 0.2.16 `hypot` for each result.
No fixture changes. No native library is linked into Blood.

The table has 33,384 hypot lines. It includes signed zero, subnormal values,
the largest finite value, infinities and NaNs. It includes each scaling and
exponent-gap boundary and its adjacent values. A fixed integer sequence adds
pairs across all finite exponents. Signs and operand order are varied.

`math_hypot.blood` is an exact copy of the private library source.
Blood loads only regular files in a package. This check package needs its own
copy to call the private function. The Rust example test checks that both
copies are equal. `check_hypot` belongs only to this check package.
The library function remains private.

The Blood gate step supplies `../table.tsv` before native tests run.
The tests replay it and change one result bit in a valid hypot line.
The changed table must give exactly one comparison failure.
The original table stays intact. The replay requires every case id.
It rejects missing, duplicate and unknown ids and compares result text exactly.
There is no tolerance or rounding step.

Run the Rust example tests with:

```sh
cargo test --offline --locked --example blood_table
```

Run native tests through the Blood gate step. Each compiler call uses:

```sh
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood test
```

The replay uses only the generated table. It has no board or database access.
It changes no Petri net places or transitions.

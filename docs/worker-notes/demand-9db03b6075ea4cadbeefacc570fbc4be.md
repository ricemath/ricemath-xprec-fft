I will inspect the Blood hypot port and the existing Rust table and replay checks.
I will add missing deterministic cases and exact replay checks within examples/ and blood/.
I will use the locked libm source and preserve the private port notice.
I will run focused offline tests and individual checks without the whole gate.
Read the locked hypot source and existing notices. The table and replay lack hypot; Blood 0.0.25 is available. Next add a failing table test and native replay access without a public library function.
The new Rust coverage test failed before implementation, then passed with 33,384 hypot cases. Added a check-only source link so the replay can compile the private port without exporting library math.
Blood refuses source symlinks by design. Replaced the link with an exact source copy and a Rust equality test. Running the declared Blood step and individual policy, lint, page and function-list checks.

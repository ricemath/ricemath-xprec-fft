#!/usr/bin/env bash
# Gate of the Swift package: build, tests (coverage, replay, errors, threads, page) and example.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$(readlink -f "$0")")/.."
OUT="$PWD/target/swift"
mkdir -p "$OUT"
cargo build --release --offline --locked -p ricemath-xprec-fft-capi
LIBDIR="$PWD/target/release"
[ -f "$LIBDIR/libricemath_xprec_fft_capi.so" ] || { echo "ERROR: Swift: $LIBDIR/libricemath_xprec_fft_capi.so is absent"; exit 1; }
# The replay data: the same command as the Java step of tools/gate.sh, with its output here.
cargo run --offline --locked -q -p ricemath-xprec-fft-wasm --example reference > "$OUT/reference.txt"
[ -s "$OUT/reference.txt" ] || { echo "ERROR: Swift: the replay data is empty"; exit 1; }
LINK=(-Xlinker -L -Xlinker "$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")
export XPRECFFT_REFERENCE="$OUT/reference.txt"
swift test --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee "$OUT/test.log"
COUNT=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with \([0-9]*\) failures.*/\1/p' "$OUT/test.log" | tail -n 1)
[ -n "$COUNT" ] && [ "$COUNT" -gt 0 ] || { echo "ERROR: Swift: no executed test"; exit 1; }
if grep -Eq "skipped" "$OUT/test.log"; then echo "ERROR: Swift: a test was skipped"; exit 1; fi
if ! grep -Eq "Executed $COUNT tests?, with 0 failures" "$OUT/test.log"; then echo "ERROR: Swift: a test failed"; exit 1; fi
echo "Swift: $COUNT tests executed"
# The example of the page: the page and the program must be the same text, and the output must match.
swift build --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" --product RiceMathXprecFftExample
python3 -I - swift/README.md "$OUT/example.swift" "$OUT/expected.txt" <<'PAGE'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
code = re.search(r"```swift\n(.*?)```", text, re.S).group(1)
out = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.S).group(1)
open(sys.argv[2], "w", encoding="utf-8").write(code)
open(sys.argv[3], "w", encoding="utf-8").write(out)
PAGE
cmp "$OUT/example.swift" swift/Sources/RiceMathXprecFftExample/main.swift
"$OUT/debug/RiceMathXprecFftExample" > "$OUT/actual.txt"
cmp "$OUT/expected.txt" "$OUT/actual.txt"
echo "Swift: PASS"

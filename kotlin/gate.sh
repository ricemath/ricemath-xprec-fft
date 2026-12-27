#!/usr/bin/env bash
# Gate of the Kotlin package: build, replay, errors, coverage, page and example.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "ERROR: Kotlin: javac is absent"; exit 1; }
command -v java >/dev/null 2>&1 || { echo "ERROR: Kotlin: java is absent"; exit 1; }
KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "ERROR: Kotlin: kotlin-stdlib.jar is not in $(dirname "$KOTLINC_REAL")/../lib"; exit 1; }
OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/example"
cargo build --release --offline --locked -p ricemath-xprec-fft-capi
LIB="$PWD/target/release/libricemath_xprec_fft_capi.so"
# The replay data: the same command as the Java step of tools/gate.sh, with its output here.
cargo run --offline --locked -q -p ricemath-xprec-fft-wasm --example reference > "$OUT/reference.txt"
javac --release 22 -d "$OUT/java" $(find java/src/main -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  $(find kotlin/src/main/kotlin kotlin/src/test/kotlin -name '*.kt' | sort)
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.xprec-fft.lib="$LIB" -Dxprecfft.root="$PWD" \
    -Dxprecfft.reference="$OUT/reference.txt" -cp "$OUT/java:$OUT/classes:$STDLIB:${EXTRA:-}" "$@"
}
# The example of the page: take the code and the output from the page.
python3 -I - kotlin/README.md "$OUT/example/Basic.kt" "$OUT/example/expected.txt" <<'PAGE'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
code = re.search(r"```kotlin\n(.*?)```", text, re.S).group(1)
out = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.S).group(1)
open(sys.argv[2], "w", encoding="utf-8").write(code)
open(sys.argv[3], "w", encoding="utf-8").write(out)
PAGE
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example" "$OUT/example/Basic.kt"
EXTRA="$OUT/example" run BasicKt > "$OUT/example/actual.txt"
cmp "$OUT/example/expected.txt" "$OUT/example/actual.txt"
for T in coverage replay errors; do run TestMainKt "$T"; done
run TestMainKt page "$OUT/example/actual.txt"
echo "Kotlin: PASS"

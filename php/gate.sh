#!/usr/bin/env bash
# Gate of the PHP package: declarations, build, replay, errors, loader, coverage, page and example.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$(readlink -f "$0")")/.."
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "ERROR: PHP: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "ERROR: PHP: the extension ffi is not loaded"; exit 1; }
OUT=target/php
rm -rf "$OUT"
mkdir -p "$OUT/example"
python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-xprec-fft-capi
export RICEMATH_XPREC_FFT_LIB="$PWD/target/release/libricemath_xprec_fft_capi.so"
# The replay data: the same command as the Java step of tools/gate.sh, with its output here.
cargo run --offline --locked -q -p ricemath-xprec-fft-wasm --example reference > "$OUT/reference.txt"
export XPRECFFT_REFERENCE="$PWD/$OUT/reference.txt"
for f in $(find php/src php/tests -name '*.php' | sort); do php -l "$f" >/dev/null; done
run() { php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr "$@"; }
# The example of the page: take the code and the output from the page.
python3 -I - php/README.md "$OUT/example/basic.php" "$OUT/example/expected.txt" <<'PAGE'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
code = re.search(r"```php\n(.*?)```", text, re.S).group(1)
out = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.S).group(1)
open(sys.argv[2], "w", encoding="utf-8").write(code)
open(sys.argv[3], "w", encoding="utf-8").write(out)
PAGE
php -l "$OUT/example/basic.php" >/dev/null
run "$OUT/example/basic.php" > "$OUT/example/actual.txt"
cmp "$OUT/example/expected.txt" "$OUT/example/actual.txt"
for T in coverage replay errors loader; do run "php/tests/$T.php"; done
run php/tests/page.php "$OUT/example/actual.txt"
echo "PHP: PASS"

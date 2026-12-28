#!/usr/bin/env bash
# Gate of the Visual Basic package: build, replay, errors, page and example.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$(readlink -f "$0")")/.."
OUT=target/vb
mkdir -p "$OUT/nosrc" "$OUT/example"
cargo build --release --offline --locked -p ricemath-xprec-fft-capi
LIB="$PWD/target/release/libricemath_xprec_fft_capi.so"
# The replay data is tests/fixtures/values.tsv, the file of the C# step of tools/gate.sh. No step writes it.
[ -f tests/fixtures/values.tsv ] || { echo "ERROR: Visual Basic: tests/fixtures/values.tsv is absent"; exit 1; }
# The example of the page: take the code and the output from the page.
python3 -I - vb/README.md "$OUT/example/Program.vb" "$OUT/example/expected.txt" <<'PAGE'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
code = re.search(r"```vb\n(.*?)```", text, re.S).group(1)
out = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.S).group(1)
open(sys.argv[2], "w", encoding="utf-8").write(code)
open(sys.argv[3], "w", encoding="utf-8").write(out)
PAGE
cmp "$OUT/example/Program.vb" vb/example/Program.vb || { echo "ERROR: Visual Basic: vb/example/Program.vb differs from the page"; exit 1; }
for P in vb/example/Example.vbproj vb/tests/RiceMath.XprecFft.Vb.Tests.vbproj; do
  dotnet build "$P" -c Release -warnaserror --nologo -p:RestoreSources="$PWD/$OUT/nosrc"
done
export RICEMATH_XPREC_FFT_LIB="$LIB"
dotnet "$OUT/bin/RiceMath.XprecFft.Vb.Tests/Release/net10.0/RiceMath.XprecFft.Vb.Tests.dll"
dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example/actual.txt"
cmp "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Visual Basic: PASS"

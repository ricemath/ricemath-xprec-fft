#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
PWD_GATE=$PWD
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each language folder has each function of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py

step "workflow files are valid YAML"
python3 -I tools/check_workflow_yaml.py --self-test
python3 -I tools/check_workflow_yaml.py .github/workflows

step "generated C header and documented example"
python3 -I tools/gen_capi.py --check

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  gcc -std=c99 $W $C_INC capi/examples/basic.c target/release/libricemath_xprec_fft_capi.a -ldl -lpthread -lm -o target/release/capi-example
  python3 -I tools/gen_capi.py --example-output "$(target/release/capi-example)"
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "wasm package: build, JavaScript types, Node replay of the fixtures"
if have node && have tsc && rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-xprec-fft-wasm
  WASM=target/wasm32-unknown-unknown/release/ricemath_xprec_fft_wasm.wasm
  cp "$WASM" wasm/js/xprec_fft.wasm
  cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
  for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cmp "$f" "wasm/js/$f"; done
  grep -q 'NOTICE' .github/workflows/c-release.yml
  tsc -p wasm/js/tsconfig.json
  tsc -p wasm/js/tsconfig.types.json
  CARGO_VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
  grep -q "\"version\": \"$CARGO_VERSION\"" wasm/js/package.json
  cargo run --offline --locked $J -q -p ricemath-xprec-fft-wasm --example reference > target/wasm-reference.txt
  node wasm/js/test/replay.mjs "$WASM" target/wasm-reference.txt .
  node wasm/js/test/npm_page.mjs .
fi
step "third-party notices: NOTICE holds the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check

step "Python package: offline build, fixtures, threads and wheel"
cargo build --offline --locked $J --release -p ricemath-xprec-fft-capi
PY_LIBRARY=$(python3 -c 'import sys; print(("" if sys.platform == "win32" else "lib") + "ricemath_xprec_fft_capi" + (".dll" if sys.platform == "win32" else ".dylib" if sys.platform == "darwin" else ".so"))')
mkdir -p target/python-package/pyrmathxprecfft/_lib
cp python/pyrmathxprecfft/*.py python/pyrmathxprecfft/py.typed target/python-package/pyrmathxprecfft/
cp "target/release/$PY_LIBRARY" target/python-package/pyrmathxprecfft/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
cp LICENSE-MIT LICENSE-APACHE NOTICE target/python-package/pyrmathxprecfft/
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cmp "$f" "target/python-package/pyrmathxprecfft/$f"; cmp "$f" "python/$f"; done
cargo run --offline --locked $J -q -p ricemath-xprec-fft-wasm --example reference > target/python-reference.txt
PYTHONPATH=target/python-package python3 -m unittest discover -s python/tests -v
if have ruff; then ruff check --config tools/lint/ruff.toml python; fi
if have mypy; then mypy --strict python/pyrmathxprecfft; fi
step "R package: offline install, fixtures and uncertainty replay"
if have R && have Rscript; then
  Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) stop("testthat is required")'
  mkdir -p target/r-library target/r-source
  cp -R r/. target/r-source/
  RM_XPRECFFT_ROOT="$PWD" R CMD INSTALL --preclean --library=target/r-library target/r-source
  cargo run --offline --locked $J -q -p ricemath-xprec-fft-wasm --example reference > target/r-reference.txt
  RM_XPRECFFT_ROOT="$PWD" RM_XPRECFFT_REFERENCE="$PWD/target/r-reference.txt" R_LIBS="$PWD/target/r-library" \
    Rscript -e 'library(rmathxprecfft); testthat::test_dir("r/tests/testthat", stop_on_failure = TRUE, stop_on_warning = TRUE)'
  R_LIBS="$PWD/target/r-library" Rscript -e 'tools::Rd2ex("r/man/rmathxprecfft.Rd", out = "target/r-examples.R"); library(rmathxprecfft); source("target/r-examples.R")'
fi
step "Java package: jar with the C library, replay from the jar, pom.xml"
if have javac && have jar; then
  CARGO_VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
  python3 -I - "$CARGO_VERSION" <<'JAVA_POM'
import sys
import xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def text(path):
    node = root.find(path, ns)
    assert node is not None and node.text and node.text.strip(), path
    return node.text.strip()
assert text("m:groupId") == "com.ricemath"
assert text("m:artifactId") == "ricemath-xprec-fft"
assert text("m:version") == sys.argv[1], "pom.xml version differs from Cargo.toml"
for field in ("m:name", "m:description", "m:url", "m:scm/m:url", "m:developers/m:developer/m:name"):
    text(field)
assert [n.text for n in root.findall("m:licenses/m:license/m:name", ns)] == ["MIT License", "Apache License, Version 2.0"]
assert root.find("m:dependencies", ns) is None, "no dependency is allowed"
print("pom.xml PASS")
JAVA_POM
  JAVA_OS=$(python3 -c 'import sys; print({"linux": "linux", "darwin": "macos", "win32": "windows"}[sys.platform])')
  JAVA_ARCH=$(python3 -c 'import platform; print({"x86_64": "x86_64", "amd64": "x86_64", "aarch64": "aarch64", "arm64": "aarch64"}[platform.machine().lower()])')
  rm -rf target/java-jar && mkdir -p target/java-jar/classes "target/java-jar/native/$JAVA_OS-$JAVA_ARCH" target/java-jar/test
  javac -Xlint:all -Werror --release 22 -d target/java-jar/classes $(find java/src/main -name '*.java' | sort)
  cp "target/release/$PY_LIBRARY" "target/java-jar/native/$JAVA_OS-$JAVA_ARCH/"
  jar --create --file target/java-jar/xprec-fft.jar -C target/java-jar/classes . -C target/java-jar native
  javac -Xlint:all -Werror -d target/java-jar/test -cp target/java-jar/xprec-fft.jar $(find java/src/test -name '*.java' | sort)
  cargo run --offline --locked $J -q -p ricemath-xprec-fft-wasm --example reference > target/java-reference.txt
  env -u RICEMATH_XPREC_FFT_LIB java --enable-native-access=ALL-UNNAMED -Dxprecfft.root="$PWD" \
    -cp target/java-jar/xprec-fft.jar:target/java-jar/test ReplayTest
  env -u RICEMATH_XPREC_FFT_LIB java --enable-native-access=ALL-UNNAMED -cp target/java-jar/xprec-fft.jar:target/java-jar/test PlatformTest
  for JAVA_TEST in CoverageTest ErrorTest; do
    env -u RICEMATH_XPREC_FFT_LIB java --enable-native-access=ALL-UNNAMED -Dxprecfft.root="$PWD" \
      -cp target/java-jar/xprec-fft.jar:target/java-jar/test "$JAVA_TEST"
  done
  javadoc -Xdoclint:all -Xwerror -quiet -d target/java-jar/doc $(find java/src/main -name '*.java' | sort)
else
  echo "ERROR: javac and jar are required for the Java package"; exit 1
fi
step "C# package: build with no package source, format check, tests"
command -v dotnet >/dev/null 2>&1 || { echo "ERROR: dotnet is required"; exit 1; }
RICEMATH_XPREC_FFT_LIB="$PWD/target/release/$PY_LIBRARY"; export RICEMATH_XPREC_FFT_LIB
dotnet build csharp/tests/RiceMath.XprecFft.Tests.csproj --configuration Release --nologo
dotnet format csharp/tests/RiceMath.XprecFft.Tests.csproj --verify-no-changes --no-restore
dotnet target/csharp/bin/RiceMath.XprecFft.Tests/Release/net10.0/RiceMath.XprecFft.Tests.dll
unset RICEMATH_XPREC_FFT_LIB
step "C# package: pack for this platform, replay from the local folder"
bash csharp/pack.sh
NUGET_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
NUGET_RID=$(python3 -c 'import platform, sys; o = {"linux": "linux", "darwin": "osx", "win32": "win"}[sys.platform]; a = {"x86_64": "x64", "amd64": "x64", "aarch64": "arm64", "arm64": "arm64"}[platform.machine().lower()]; print(o + "-" + a)')
python3 -I csharp/tools/check_nupkg.py "$PWD/target/csharp/pkg" "$NUGET_VERSION" "$NUGET_RID" "$PY_LIBRARY"
step "Fortran package: C declarations, fixtures, uncertainty and errors"
command -v gfortran >/dev/null 2>&1 || { echo "ERROR: gfortran is required"; exit 1; }
command -v fpm >/dev/null 2>&1 || { echo "ERROR: fpm is required"; exit 1; }
python3 -I fortran/tools/gen_bindings.py --check
cargo run --offline --locked $J -q -p ricemath-xprec-fft-wasm --example reference > target/fortran-reference.txt
(
  cd fortran
  F_LINK="-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
  F_FLAGS="-Wall -Wextra -Werror -fcheck=all -fbacktrace"
  fpm test --compiler gfortran --flag "$F_FLAGS" --c-flag "-I$PWD/../capi/include" --link-flag "$F_LINK"
  fpm run --example basic --compiler gfortran --flag "$F_FLAGS" --link-flag "$F_LINK" > ../target/fortran-example.txt
)
python3 -I - <<'FORTRAN_PAGE'
from pathlib import Path
page = Path("fortran/README.md").read_text()
example = Path("fortran/example/basic.f90").read_text()
assert "```fortran\n" + example + "```" in page, "Fortran example differs from the page"
output = Path("target/fortran-example.txt").read_text().strip()
assert output == "3.  10.   8.", repr(output)
assert "```text\n" + output + "\n```" in page, "Fortran output differs from the page"
print("Fortran page example PASS")
FORTRAN_PAGE
step "COBOL package: fixtures, uncertainty and errors"
command -v cobc >/dev/null 2>&1 || { echo "ERROR: cobc (GnuCOBOL 3 or later) is required"; exit 1; }
cobc --version | head -n 1 | grep -Eq 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' || { echo "ERROR: cobc must be GnuCOBOL 3 or later"; exit 1; }
mkdir -p target/cobol
cargo run --offline --locked $J -q -p ricemath-xprec-fft-wasm --example reference > target/fortran-reference.txt
(
  COB_CC=/usr/bin/gcc; export COB_CC
  C_LINK="-L$PWD/target/release -lricemath_xprec_fft_capi -Q -Wl,--no-as-needed -Q -Wl,-rpath,$PWD/target/release"
  cc -O1 -Icapi/include cobol/test/gen_cases.c -o target/cobol/gen_cases -L"$PWD/target/release" -lricemath_xprec_fft_capi -lm -Wl,-rpath,"$PWD/target/release"
  target/cobol/gen_cases tests/fixtures/values.tsv target/fortran-reference.txt > target/cobol/cases.txt
  for t in test_fixtures test_api; do
    cobc -x -free -fstatic-call -Wall -I cobol/copy -o target/cobol/$t cobol/test/$t.cob cobol/test/hexlist.cob $C_LINK
  done
  cobc -x -free -fstatic-call -Wall -I cobol/copy -o target/cobol/basic cobol/example/basic.cob $C_LINK
  target/cobol/test_fixtures target/cobol/cases.txt
  target/cobol/test_api
  target/cobol/basic > target/cobol-example.txt
)
python3 -I - <<'COBOL_PAGE'
from pathlib import Path
page = Path("cobol/README.md").read_text()
example = Path("cobol/example/basic.cob").read_text()
assert "```cobol\n" + example + "```" in page, "COBOL example differs from the page"
output = Path("target/cobol-example.txt").read_text().strip()
assert output == "3.0 10.0 8.0", repr(output)
assert "```text\n" + output + "\n```" in page, "COBOL output differs from the page"
print("COBOL page example PASS")
COBOL_PAGE
step "user pages: self-test of the page check"
python3 -I tools/check_pages.py --self-test
step "user pages: form of each page"
python3 -I tools/check_pages.py

step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "package files: the crate package is tested as the user gets it"
cargo package --list --offline --allow-dirty >/dev/null
cargo package --no-verify --allow-dirty --offline --config "patch.crates-io.ricemath-core.path='$PWD_GATE/vendor/generated/num-core'"
PKG_CRATES=(target/package/ricemath-xprec-fft-*.crate)
if [ "${#PKG_CRATES[@]}" -ne 1 ] || [ ! -f "${PKG_CRATES[0]}" ]; then echo "expected exactly one .crate file"; exit 1; fi
PKG_TMP=$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="xprecfft-pkg-"))')
mkdir "$PKG_TMP/bin" "$PKG_TMP/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  src=$(command -v "$tool" 2>/dev/null || true)
  if [ -n "$src" ]; then ln -s "$src" "$PKG_TMP/bin/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$PKG_TMP/bin/$tool"
  chmod +x "$PKG_TMP/bin/$tool"
done
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${PKG_CRATES[0]}" "$PKG_TMP/unpacked"
PKG_LOG="$PKG_TMP/test.log"
PKG_STATUS=0
(cd "$PKG_TMP"/unpacked/ricemath-xprec-fft-* && PATH="$PKG_TMP/bin" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_TARGET_DIR="$PWD_GATE/target/package-test" cargo test --offline --config "patch.crates-io.ricemath-core.path='$PWD_GATE/vendor/generated/num-core'") >"$PKG_LOG" 2>&1 || PKG_STATUS=$?
if [ "$PKG_STATUS" -ne 0 ]; then cat "$PKG_LOG"; fi
PKG_SUM=0
while IFS= read -r line; do
  case "$line" in
    "test result: ok. "*" passed"*) rest=${line#"test result: ok. "}; PKG_SUM=$((PKG_SUM + ${rest%% *})) ;;
  esac
done <"$PKG_LOG"
echo "package tests passed: $PKG_SUM"
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$PKG_TMP"
if [ "$PKG_STATUS" -ne 0 ] || [ "$PKG_SUM" -eq 0 ]; then echo "FAIL: package test"; exit 1; fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is made again and equals docs/validation-report.json"
cargo run --offline --locked $J -q --example validation_report target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "spec files cover the public functions"
python3 -I tools/check_specs.py

step "bibliography: every public function shows its sources and its method"
python3 -I tools/bibliography.py --check

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "fixture results program: native test and a run that agrees with the fixtures"
cargo test --offline --locked $J -p ricemath-xprec-fft-wasm --test fixture_results
cargo run --offline --locked $J -q -p ricemath-xprec-fft-wasm --example fixture_results > target/fixture-results.txt
tail -n 1 target/fixture-results.txt | grep -q '^END [0-9][0-9]*$'

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && have node; then node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: excel/tools/addin.mjs or node is missing"; fi

step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --erasableSyntaxOnly --allowImportingTsExtensions --verbatimModuleSyntax \
      --noUncheckedIndexedAccess --target ES2022 --module ESNext --moduleResolution Bundler \
      --skipLibCheck --lib ES2022,DOM --types node --typeRoots "$JS_TOOLS/node_modules/@types" \
      excel/tests/*.test.ts
  fi
else echo "SKIPPED: tsc is missing"; fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if have eslint && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  RICEMATH_JS_TOOLS="$JS_TOOLS" eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else echo "SKIPPED: eslint or typescript-eslint is missing"; fi
if have prettier; then prettier --config excel/package.json --check excel
else echo "SKIPPED: prettier is missing"; fi
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' \
  | grep -vE 'eslint-disable(-next-line|-line)? [A-Za-z@/-]+.* -- .+'; then
  echo "FAIL: eslint-disable without a rule and a reason"; exit 1
fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ] && have node; then node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: excel/manifest.xml or node is missing"; fi

step "Excel: custom functions under Node over the wasm module"
EXCEL_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_xprec_fft_wasm.wasm"
if have node && [ -f "$EXCEL_WASM" ]; then
  RICEMATH_XPREC_FFT_WASM="$EXCEL_WASM" node --experimental-strip-types --test excel/tests/*.test.ts
else echo "SKIPPED: node or the wasm target is missing"; fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && have tsc; then node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs or tsc is missing"; fi

# ---- XLL (Excel add-in over the C library): own declarations, cross build, lint, wine harness ----
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_missing() {
  # Gives 0 (true) and prints the SKIPPED reason when the compiler or the Rust target is missing.
  have "$XLL_CC" || return 0
  if ! rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET"; then echo "SKIPPED: Rust target $XLL_TARGET is not installed"; return 0; fi
  return 1
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Werror -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_xprec_fft_capi.a"
XLL_NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"

step "XLL: capi static library (windows-gnu)"
if ! xll_missing; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-xprec-fft-capi
fi

step "XLL: cross build with -Werror"
if ! xll_missing; then
  mkdir -p target/xll
  found=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-xprec-fft-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1 || true)
  if [ -n "$found" ]; then XLL_NATIVE="$found"; fi
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_xprecfft.xll
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
fi

step "XLL: clang-tidy and cppcheck"
if ! xll_missing; then
  XLL_SYS_INC=$(dirname "$(dirname "$("$XLL_CC" -print-file-name=include)")")/include
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -isystem "$XLL_SYS_INC" -std=c11 -Icapi/include -Iexcel-xll/src
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi

step "XLL: UDF harness under wine"
if ! xll_missing && have wine; then
  mkdir -p target/xll/wine target/xll/runtime
  chmod 700 target/xll/runtime
  cargo run --offline --locked $J --quiet -p ricemath-xprec-fft-wasm --example fixture_results > target/xll/fixture_results.tsv
  env -u WAYLAND_DISPLAY XDG_RUNTIME_DIR="$PWD/target/xll/runtime" TMPDIR="$PWD/target/xll/runtime" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
    wine target/xll/harness.exe target/xll/ricemath_xprecfft.xll target/xll/fixture_results.tsv tests/fixtures
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)
PERL_PM=$(find perl -type f -name '*.pm' | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $PERL_PM; do
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_out"; exit 1; }
  if printf '%s\n' "$pod_out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then printf '%s\n' "$pod_out"; exit 1; fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if have perlcritic; then
  perlcritic --profile perl/.perlcriticrc $PERL_FILES
fi
if grep -rnE '##[[:space:]]*no critic' perl | grep -vE '##[[:space:]]*no critic[[:space:]]*\([A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "FAIL: a '## no critic' line has no named policy and ' -- ' reason"; exit 1
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 2>/dev/null; then echo "SKIPPED: Perl module FFI::Platypus 2.00 is not installed"
elif ! perl -MTest2::V0 -e1 2>/dev/null; then echo "SKIPPED: Perl module Test2::V0 is not installed"
else
  cargo build --offline --locked $J --release -p ricemath-xprec-fft-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-xprec-fft-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_XPREC_FFT_LIB="$PWD/target/release/libricemath_xprec_fft_capi.so" RICEMATH_XPREC_FFT_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for mh_tool in "mh_style" "mh_lint" "mh_metric --ci"; do
  command -v "${mh_tool%% *}" >/dev/null 2>&1 || { echo "ERROR: ${mh_tool%% *} is required"; exit 1; }
  $mh_tool matlab
done
if grep -rnE 'mh:ignore_style' matlab | grep -vE 'mh:ignore_style[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "FAIL: mh:ignore_style without ' -- <reason>'"; exit 1
fi
if grep -rnE 'pragma[[:space:]]+Justify' matlab | grep -vE 'pragma[[:space:]]+Justify\([a-z_]+,[[:space:]]*"[^"]+",[[:space:]]*"[^"]+"\)'; then
  echo "FAIL: pragma Justify without a metric and a reason"; exit 1
fi

step "MATLAB: MEX gateway C lint"
MATLAB_SECONDS=$SECONDS
for mx_tool in mkoctfile gcc clang-tidy cppcheck octave; do
  command -v "$mx_tool" >/dev/null 2>&1 || { echo "ERROR: $mx_tool is required"; exit 1; }
done
if true; then
  OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $OCT_INC"
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla $M_INC -c matlab/src/mex_core.c -o /dev/null
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if true; then
  cargo build --offline --locked $J --release -p ricemath-xprec-fft-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_xprec_fft_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_xprecfft_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-xprec-fft-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_XPREC_FFT_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
echo "MATLAB steps: $((SECONDS - MATLAB_SECONDS)) s"

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }; }
GO_SECONDS=$SECONDS

step "Go: build, vet, standard library only (go/)"
if have_go "Go build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "Go format checks"; then
  for tool in gofumpt goimports; do
    if ! command -v "$tool" >/dev/null 2>&1; then echo "SKIPPED: $tool is not installed"; continue; fi
    out=$("$tool" -l go)
    if [ -n "$out" ]; then echo "FAIL: $tool -l lists:"; echo "$out"; exit 1; fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "Go lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "Go tests"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "Go cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi
echo "Go steps: $((SECONDS - GO_SECONDS)) s"

[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ] && export PATH="$PATH:$HOME/.local/opt/gnatcheck/gate-bin"
ADA_SECONDS=$SECONDS
for tool in gnat gprbuild gnatformat gnatcheck gnatprove; do
  command -v "$tool" >/dev/null 2>&1 || { echo "FAIL: required tool $tool is not installed"; exit 1; }
done
aunit_found=no
for d in ${GPR_PROJECT_PATH:-/nonexistent} "$(dirname "$(command -v gnat)")/../share/gpr" /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
  [ -f "$d/aunit.gpr" ] && aunit_found=yes
done
[ "$aunit_found" = yes ] || { echo "FAIL: required tool AUnit is not installed"; exit 1; }
ADA_BUILD="$PWD/target/ada"

step "Ada: build with warnings as errors (ada/)"
gprbuild -q -P ada/ricemath_xprec_fft.gpr "-XXPREC_BUILD_DIR=$ADA_BUILD"

step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_xprec_fft.gpr "-XXPREC_BUILD_DIR=$ADA_BUILD"

step "Ada: gnatcheck (ada/gnatcheck.rules)"
# gnatcheck -q prints nothing on a finding; the findings are in gnatcheck.out of the object folder.
# Remove an old file first, so that the step never prints findings of an earlier run.
GNATCHECK_OUT="$ADA_BUILD/lib/gnatcheck.out"
GNATCHECK_RUN="$ADA_BUILD/gnatcheck.run.out"
rm -f "$GNATCHECK_OUT"
if ! gnatcheck -q -P ada/ricemath_xprec_fft.gpr "-XXPREC_BUILD_DIR=$ADA_BUILD" -rules -from="$PWD/ada/gnatcheck.rules" >"$GNATCHECK_RUN" 2>&1; then
  echo "FAIL: gnatcheck found rule violations. Findings (file:line:column and rule text):"
  if [ -f "$GNATCHECK_OUT" ] && grep -E -q '[^ ]+:[0-9]+:[0-9]+:' "$GNATCHECK_OUT"; then
    grep -E '[^ ]+:[0-9]+:[0-9]+:' "$GNATCHECK_OUT"
  else
    echo "No finding with file, line and column was found. Looked for: $GNATCHECK_OUT"
    echo "Output of gnatcheck:"
    cat "$GNATCHECK_RUN"
  fi
  exit 1
fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
gnatprove -P ada/ricemath_xprec_fft.gpr "-XXPREC_BUILD_DIR=$ADA_BUILD" --level=2 --mode=silver -j2 --no-subprojects

step "Ada: AUnit tests for Float and Long_Float"
gprbuild -q -P ada/tests/tests.gpr "-XXPREC_BUILD_DIR=$ADA_BUILD"
"$ADA_BUILD/bin/test_runner" | tee "$ADA_BUILD/test.out"
grep -q ' Failures: *0\| 0 Failed\|OK' "$ADA_BUILD/test.out"
! grep -q 'FAIL\|Error' "$ADA_BUILD/test.out"
test -z "$(git status --porcelain -- ada)" || { echo "FAIL: the Ada build left files under ada/"; exit 1; }
echo "Ada steps: $((SECONDS - ADA_SECONDS)) s"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'

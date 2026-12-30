# Small rules of the repository, the parts list and the pkg-config file of the C package.
step "Basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Parts list and pkg-config file of the C package"
BASICS_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-xprec-fft-capi "$BASICS_DIR/capi.cdx.json"
grep -q '"bomFormat": "CycloneDX"' "$BASICS_DIR/capi.cdx.json"
mkdir -p "$BASICS_DIR/pkg/include" "$BASICS_DIR/pkg/lib"
cp capi/include/*.h "$BASICS_DIR/pkg/include/"
cp target/release/libricemath_xprec_fft_capi.so "$BASICS_DIR/pkg/lib/" 2>/dev/null || cp target/release/libricemath_xprec_fft_capi.dylib "$BASICS_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_DIR/pkg" ricemath_xprec_fft_capi
PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --exists ricemath_xprec_fft_capi
# shellcheck disable=SC2046
cc -std=c99 capi/examples/basic.c $(PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_xprec_fft_capi) -Wl,-rpath,"$BASICS_DIR/pkg/lib" -o "$BASICS_DIR/basic"
"$BASICS_DIR/basic" > /dev/null
rm -rf "$BASICS_DIR"

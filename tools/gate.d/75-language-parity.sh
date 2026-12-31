step "C library exports equal the C header; programs of docs/c-api.md run"
cargo build --offline --locked --release -p ricemath-xprec-fft-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_xprec_fft_capi.so
python3 -I tools/check_c_page.py target/release

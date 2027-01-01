# Blood port: unit tests, lint and the replay of the Rust table (offline, memory limited).
step "Blood: tests, lint and replay of the Rust table"
if command -v blood >/dev/null 2>&1; then
  mkdir -p target/blood
  cp -R blood target/blood/work.new
  rm -rf target/blood/work
  mv target/blood/work.new target/blood/work
  cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
  blood_run() { (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@"); }
  blood_run check
  blood_run test
  blood_run lint
  blood_run build check.main -o ../check_bin
  target/blood/check_bin target/blood/table.tsv
else
  echo "Blood: skipped, the blood tool is not installed"
fi

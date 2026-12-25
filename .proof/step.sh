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

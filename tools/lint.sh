#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
export PATH LC_ALL=C.UTF-8
PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"; export PERL5LIB
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: the files of the repository below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files -- "$folder/$pattern"; done | sort -u
}

lint_capi() {
    for c in $(files capi '*.c'); do
        gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -I capi/include -c "$c" -o "$OUT/c.o" || return 1
    done
    for h in $(files capi 'include/*.h'); do
        echo "#include \"$h\"" | gcc -std=c11 -Wall -Wextra -Wpedantic -Werror -fsyntax-only -I . -x c - || return 1
        echo "#include \"$h\"" | g++ -std=c++11 -Wall -Wextra -Wpedantic -Werror -fsyntax-only -I . -x c++ - || return 1
    done
}

type_check() { # each TypeScript project below the folder
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    type_check wasm || return 1
    [ -z "$(files wasm 'js/*.js')" ] || tsc -p tools/lint/tsconfig.lint.json
}

lint_go() {
    test -z "$(gofmt -l go | tee /dev/stderr)" || return 1
    test -z "$(gofumpt -l go | tee /dev/stderr)" || return 1
    test -z "$(goimports -l go | tee /dev/stderr)" || return 1
    (cd go && go vet ./... && staticcheck ./... && golangci-lint run --config .golangci.yml ./...)
}

lint_ada() {
    gnatcheck -q -P ada/ricemath_xprec_fft.gpr "-XXPREC_BUILD_DIR=$OUT/ada" -rules -from="$PWD/ada/gnatcheck.rules" || {
        cat "$OUT"/ada/lib/gnatcheck.out 2>/dev/null
        return 1
    }
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java')
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() { # a file waits until the modules that it uses exist
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/log" || wait="$wait $f"
        done
        [ "$wait" != " $todo" ] && [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/log" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    perlcritic --quiet --profile perl/.perlcriticrc perl/lib perl/t perl/Makefile.PL || return 1
    for f in $(files perl '*.pm'); do
        podchecker -warnings -warnings "$f" 2>&1 | tee "$OUT/pod"
        ! grep -q '^\*\*\* \(ERROR\|WARNING\)' "$OUT/pod" || return 1
    done
    for f in $(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL'); do
        perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" - || return 1
    done
}

lint_matlab() {
    mh_lint --brief matlab || return 1
    mh_metric --ci matlab || return 1
    [ ! -e matlab/miss_hit.cfg ] || mh_style --brief matlab
}

lint_excel() {
    type_check excel || return 1
    if [ -f excel/.eslintrc.json ]; then
        ESLINT_USE_FLAT_CONFIG=false node "$JS/eslint/bin/eslint.js" --no-eslintrc -c excel/.eslintrc.json 'excel/tests/*.mjs'
    elif [ -f excel/eslint.config.mjs ]; then
        RICEMATH_JS_TOOLS=${JS%/node_modules} node "$JS/eslint/bin/eslint.js" --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests || return 1
        node "$JS/prettier/bin/prettier.cjs" --config excel/package.json --check excel
    fi
}

required_tools() {
    missing=0
    for tool in "$@"; do
        command -v "$tool" >/dev/null 2>&1 || { echo "MISSING TOOL: $tool" >&2; missing=1; }
    done
    return "$missing"
}

language_tools() {
    case "$1" in
        capi) required_tools gcc g++ ;;
        wasm) required_tools node tsc ;;
        go) required_tools go gofmt gofumpt goimports staticcheck golangci-lint ;;
        ada) required_tools gnatcheck ;;
        r) required_tools Rscript ;;
        java) required_tools javac ;;
        csharp) required_tools dotnet ;;
        fortran) required_tools gfortran ;;
        cobol) required_tools cobc ;;
        perl) required_tools perlcritic perltidy podchecker ;;
        matlab) required_tools mh_lint mh_metric mh_style ;;
        excel) required_tools node tsc ;;
    esac
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    (language_tools "$language" && lint_"$language") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"

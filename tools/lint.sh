#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export GOMAXPROCS=2 DOTNET_PROCESSOR_COUNT=2
OUT=$(mktemp -d) || exit 1
trap 'python3 -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"
export RICEMATH_ADA_OBJ="$OUT/ada"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

lint_capi() {
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"
C_FILES=$(files capi "*.c")
W="-Wall -Wextra -Wpedantic -Werror"
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
}

lint_wasm() {
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "no JavaScript files: nothing to check"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
}

lint_go() {
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
(cd go && go vet ./...)
}

lint_ada() {
gnatformat --check -P ada/ricemath_ht_hx.gpr
(cd ada && gnatcheck -q -P ricemath_ht_hx.gpr -rules -from=gnatcheck.rules)
}

lint_java() {
JAVA_CLASSES="$OUT/java"
mkdir -p "$JAVA_CLASSES" "$OUT/java-test"
javac -Xlint:all -Werror --release 22 -d "$JAVA_CLASSES" java/src/main/java/com/ricemath/hthx/*.java
javac -Xlint:all -Werror --release 22 -cp "$JAVA_CLASSES" -d "$OUT/java-test" \
  java/src/test/java/com/ricemath/hthx/*.java java/examples/Example.java
}

lint_perl() {
PERL_FILES=$(files perl "*.pm" "*.t" "*.pl" "Makefile.PL")
for f in $(find perl -type f -name '*.pm' | sort); do
  if pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
    printf '%s\n' "$pod_output"
    if printf '%s\n' "$pod_output" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
  else
    printf '%s\n' "$pod_output"
    exit 1
  fi
done

# Validate the syntax of lint exceptions.
perl -e '
  while (<>) {
    next unless /##\s*no\s+critic\b/;
    if (!/## no critic \([A-Za-z]\w*(?:::\w+)*(?:\s+[A-Za-z]\w*(?:::\w+)*)*\) -- \S.*$/) {
      die "$ARGV:$.: lint exception needs named policies and a reason\n";
    }
  }
' $PERL_FILES
perlcritic --profile perl/.perlcriticrc $PERL_FILES

for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" > "$OUT/tidy" || return 1
  diff -u "$f" "$OUT/tidy" || return 1
done

}

lint_matlab() {
python3 - <<'CHECK_MATLAB'
import pathlib
import re
for path in pathlib.Path('matlab').rglob('*.m'):
    for line in path.read_text().splitlines():
        if 'mh:ignore_style' in line and not re.search(r'mh:ignore_style -- \S', line):
            raise SystemExit(f'{path}: style exception needs a reason')
        if 'pragma Justify' in line and not re.search(r'Justify\(\w+, "[^"]+", "[^"\s][^"]*"\);', line):
            raise SystemExit(f'{path}: metric exception needs a reason')
CHECK_MATLAB
mh_style --single matlab/
mh_lint --single matlab/
mh_metric --single --ci matlab/
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
MATLAB_SYSTEM=$(mkoctfile -p OCTINCLUDEDIR)
MATLAB_W="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
gcc -std=c99 $MATLAB_W $MATLAB_INC -isystem "$MATLAB_SYSTEM" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_SYSTEM"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC --include="$MATLAB_SYSTEM/mex.h" matlab/src/mex_core.c
}

lint_excel() {
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

# Validate the syntax of lint exceptions.
python3 - <<'CHECK_EXCEL'
import pathlib
import re
for path in sorted(pathlib.Path('excel').rglob('*')):
    if path.suffix not in {'.ts', '.js', '.mjs'}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if 'eslint-disable' in line and not re.fullmatch(
            r'\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*', line
        ):
            raise SystemExit(f'{path}:{number}: lint exception needs named rules and a reason')
CHECK_EXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
}

lint_excel_xll() {
XLL_INC="-I capi/include -I excel-xll/src"
XLL_WARN="-std=c11 -Wall -Wextra -Wpedantic -Werror"
for f in excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c; do
  x86_64-w64-mingw32-gcc $XLL_WARN $XLL_INC -fanalyzer -c "$f" -o "$OUT/check.o"
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet "$f" -- --target=x86_64-w64-windows-gnu -std=c11 $XLL_INC -isystem /usr/x86_64-w64-mingw32/include
done
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --platform=win64 --quiet $XLL_INC excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() {
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        pending=
        progress=0
        for f in $todo; do
            if gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostics"; then
                progress=1
            else
                pending="$pending $f"
            fi
        done
        [ "$progress" = 1 ] || { cat "$OUT/diagnostics" >&2; return 1; }
        todo=$pending
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_kotlin() {
    mkdir -p "$OUT/kotlin-java"
    javac --release 22 -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/hthx/*.java
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java" -d "$OUT/kotlin" \
        kotlin/src/main/kotlin/com/ricemath/hthx/kotlin/*.kt kotlin/src/test/kotlin/*.kt
}

lint_php() {
    for file in $(files php '*.php'); do php -l "$file" >/dev/null || return 1; done
}

lint_swift() {
    for file in $(files swift '*.swift'); do swiftc -frontend -parse "$file" || return 1; done
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
# Two independent language checks may run together; each has its own scratch directory.
RESULTS=$OUT
run_lint() {
    language=$1
    function_name=$(printf '%s' "$language" | tr - _)
    # A simple command preserves errexit inside the function, including loops and pipelines.
    (
        OUT="$RESULTS/$language"
        mkdir -p "$OUT"
        export RICEMATH_ADA_OBJ="$OUT/ada"
        set -e
        lint_"$function_name"
    ) >"$RESULTS/$language.txt" 2>&1
    status=$?
    if [ "$status" -ne 0 ]; then
        cat "$RESULTS/$language.txt"
        echo "lint: $language has findings"
        touch "$RESULTS/red"
    fi
    echo "lint: $language is done"
}

first_pid=
second_pid=
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    # Reuse whichever slot finishes first, without starting more than two workers.
    while [ -n "$first_pid" ] && [ -n "$second_pid" ]; do
        if ! kill -0 "$first_pid" 2>/dev/null; then
            wait "$first_pid"
            first_pid=
        elif ! kill -0 "$second_pid" 2>/dev/null; then
            wait "$second_pid"
            second_pid=
        else
            sleep 0.1
        fi
    done
    run_lint "$language" &
    if [ -z "$first_pid" ]; then first_pid=$!; else second_pid=$!; fi
done
[ -z "$first_pid" ] || wait "$first_pid"
[ -z "$second_pid" ] || wait "$second_pid"
test ! -e "$RESULTS/red"

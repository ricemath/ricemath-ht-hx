#!/bin/sh
# Step: each language gate (Kotlin, PHP, Swift, Visual Basic) stops with "MISSING TOOL: NAME" when its tool is not installed.
# Plain POSIX sh: the gate reads this step with dash. Rule LIB-GAT-02: a missing tool fails the gate and is named; no SKIPPED line.
# The folder target/language-gate-tools/bin holds only bash, dirname and readlink, so the tools of the gates are missing there.

step "Language gates: a missing tool stops the gate and is named"
lang_root=$(pwd)
lang_bin="$lang_root/target/language-gate-tools/bin"
mkdir -p "$lang_bin"
for lang_prog in bash dirname readlink; do
  ln -sf "$(command -v "$lang_prog")" "$lang_bin/$lang_prog"
done

lang_red=0
for lang_entry in "kotlin:kotlinc" "php:php" "swift:swift" "vb:dotnet"; do
  lang_dir=${lang_entry%%:*}
  lang_tool=${lang_entry#*:}
  lang_status=0
  lang_out=$(PATH="$lang_bin" "$lang_bin/bash" "$lang_root/$lang_dir/gate.sh" 2>&1) || lang_status=$?
  if [ "$lang_status" -ne 1 ]; then
    echo "language gate tools: $lang_dir/gate.sh ends with status $lang_status without $lang_tool (want 1)" >&2
    lang_red=1
  fi
  if ! printf '%s\n' "$lang_out" | grep -qx "MISSING TOOL: $lang_tool"; then
    echo "language gate tools: $lang_dir/gate.sh does not print MISSING TOOL: $lang_tool" >&2
    lang_red=1
  fi
done

lang_skip=$(cd "$lang_root" && grep -n 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh 2>/dev/null || true)
if [ -n "$lang_skip" ]; then
  echo "language gate tools: a gate script still has a skipped check:" >&2
  printf '%s\n' "$lang_skip" >&2
  lang_red=1
fi

if [ "$lang_red" -ne 0 ]; then
  exit 1
fi
echo "language gate tools: the four language gates stop with MISSING TOOL when their tool is missing"

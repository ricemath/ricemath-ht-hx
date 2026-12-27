#!/usr/bin/env bash
# Copy the release licence files into python/ before a wheel build.
set -euo pipefail

cd "$(dirname "$0")/../.."
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ ! -f "$file" ]]; then
    printf 'stage_licences: missing root file: %s\n' "$file" >&2
    exit 1
  fi
done
cp LICENSE-MIT LICENSE-APACHE NOTICE python/

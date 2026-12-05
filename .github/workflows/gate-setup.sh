#!/usr/bin/env bash
# Install gate prerequisites in CI; the gate itself stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y build-essential clang-tidy cppcheck libffi-platypus-perl \
  liboctave-dev libperl-critic-perl libtest2-suite-perl octave perltidy
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown
rustup component add rustfmt clippy
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-save --package-lock=false \
  typescript@5.9.3 typescript-eslint@8.74.0 eslint@9.39.5 prettier@3.10.1 @types/node@22.20.7
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml

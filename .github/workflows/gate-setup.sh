#!/usr/bin/env bash
# Install gate prerequisites in CI; the gate itself stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
# Use one archive snapshot for fixed versions of the distribution tools.
sudo apt-get --snapshot 20261201T000000Z update
sudo apt-get --snapshot 20261201T000000Z install -y gcc-aarch64-linux-gnu qemu-user libc6-dev-arm64-cross build-essential clang-tidy cppcheck libffi-platypus-perl \
  octave-dev libperl-critic-perl libtest2-suite-perl octave perltidy \
  gcc-mingw-w64-x86-64 wine python3-dev python3-pip python3-venv r-base r-cran-testthat gfortran gnucobol openjdk-22-jdk-headless dotnet-sdk-10.0
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
rustup component add rustfmt clippy
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-save --package-lock=false \
  typescript@5.9.3 typescript-eslint@8.74.0 eslint@9.39.5 prettier@3.10.1 @types/node@22.20.7
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0 fpm==0.12.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml

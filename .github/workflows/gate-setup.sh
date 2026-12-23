#!/usr/bin/env bash
# Network setup runs before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y build-essential gfortran clang-tidy cppcheck gcc-mingw-w64-x86-64 \
  octave-dev octave wine wine64 cpanminus python3-venv default-jdk-headless
# Keep Perl tools ahead of the system packages.
export PATH="$HOME/perl5/bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cpanm --local-lib "$HOME/perl5" --notest \
  Perl::Tidy@20260826 Perl::Critic@1.156 Test2::Suite@0.000162
mkdir -p "$HOME/.local/bin"
curl -fsSL -o "$HOME/.local/bin/fpm" https://github.com/fortran-lang/fpm/releases/download/v0.10.1/fpm-0.10.1-linux-x86_64
chmod +x "$HOME/.local/bin/fpm"
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 \
  maturin==1.16.0 setuptools==78.1.1 wheel==0.46.3
export GOMAXPROCS=2
go install -p 2 mvdan.cc/gofumpt@v0.8.0
go install -p 2 golang.org/x/tools/cmd/goimports@v0.31.0
go install -p 2 honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install -p 2 github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  typescript@5.9.3 eslint@9.39.5 prettier@3.10.2 @types/node@22.20.7 typescript-eslint@8.74.0
nice -n 10 cargo fetch --locked
nice -n 10 cargo fetch --locked --manifest-path capi/Cargo.toml
nice -n 10 cargo fetch --locked --manifest-path python/pyo3/Cargo.toml

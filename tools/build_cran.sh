#!/usr/bin/env bash
# Makes the self-contained CRAN source package of the R package from r/ and the crate.
# Usage: tools/build_cran.sh [output-folder]   (default: target/cran)
# Result: <output-folder>/ricemathgum_<version>.tar.gz. Nothing is uploaded.
# Offline: the crates come from the cargo cache. The archive has fixed times and order, so two runs
# give the same bytes.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$PWD"
export PATH="$HOME/.cargo/bin:$PATH:$HOME/.local/rlang/bin"
export CARGO_NET_OFFLINE=true
OUT="${1:-target/cran}"
# The time of the last commit (SOURCE_DATE_EPOCH when it is set): the time of each file and the Packaged field.
STAMP="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}"
PACKAGED="$(date -u -d "@$STAMP" '+%Y-%m-%d %H:%M:%S UTC')"
MAX_BYTES=$((10 * 1024 * 1024))
STAGE="$PWD/target/cran-stage"
OUT="$(mkdir -p "$OUT" && cd "$OUT" && pwd)"

rm -rf "$STAGE"
mkdir -p "$STAGE/build"
PKG="$STAGE/ricemathgum"
mkdir -p "$PKG/src/rust" "$PKG/inst"

# 1. The R package: the files of r/ without the development files.
cp -r r/R r/man r/tests r/NAMESPACE r/.Rbuildignore "$PKG/"
cp r/src/gum.c r/src/gum_impl.h "$PKG/src/"
cp r/cran/DESCRIPTION r/cran/LICENSE r/cran/configure "$PKG/"
cp r/cran/configure "$PKG/configure.win"
cp r/cran/AUTHORS "$PKG/inst/AUTHORS"
cp r/cran/Makevars.in "$PKG/src/Makevars.in"
cp r/cran/Makevars.win "$PKG/src/Makevars.win"
printf '#!/bin/sh\nrm -Rf src/rtarget src/rust/vendor src/rust/.cargo src/libgumcapi.a src/*.o src/*.so src/*.dll\n' >"$PKG/cleanup"
chmod +x "$PKG/configure" "$PKG/configure.win" "$PKG/cleanup"

# 2. The crate and the C library, in a workspace of two members.
RUST="$PKG/src/rust"
mkdir -p "$RUST/capi"
cp -r src "$RUST/src"
cp Cargo.lock README.md LICENSE-MIT LICENSE-APACHE "$RUST/"
sed -e 's|^members = .*|members = ["capi"]|' -e '/^exclude = /d' Cargo.toml >"$RUST/Cargo.toml"
cp -r capi/src capi/include capi/Cargo.toml capi/build.rs "$RUST/capi/"

# 3. cargo vendor, packed with xz (fixed order and times).
(
  cd "$RUST"
  mkdir -p .cargo
  # Path patches are not included by cargo vendor, so carry the checked local dependency too.
  # The patch needs the folder while cargo vendor reads the lock file; cargo vendor then empties
  # the vendor folder, so the copy is made again after it.
  mkdir -p vendor/generated
  cp -r "$ROOT/vendor/generated/num-core" vendor/generated/num-core
  cargo vendor --offline --locked vendor >.cargo/config.toml
  mkdir -p vendor/generated
  cp -r "$ROOT/vendor/generated/num-core" vendor/generated/num-core
  # Keep the source-replacement text of cargo vendor, with the folder of the vendored crates.
  find vendor -type f -name '.cargo-ok' -delete
  find . -exec touch -h -d "@$STAMP" {} +
  tar --sort=name --mtime="@$STAMP" --owner=0 --group=0 --numeric-owner -cf - .cargo vendor \
    | xz -9e -T1 >vendor.tar.xz
  rm -rf vendor .cargo
)

# 4. R CMD build, then pack again with fixed times, so that two runs give the same bytes.
(cd "$STAGE/build" && R CMD build --no-build-vignettes --no-manual "$PKG" >"$STAGE/build.log" 2>&1) \
  || { cat "$STAGE/build.log" >&2; exit 1; }
NAME="$(cd "$STAGE/build" && ls ricemathgum_*.tar.gz)"
mkdir -p "$STAGE/unpack"
tar -xzf "$STAGE/build/$NAME" -C "$STAGE/unpack"
sed -i "s|^Packaged: .*|Packaged: $PACKAGED; builder|" "$STAGE/unpack/ricemathgum/DESCRIPTION"
(
  cd "$STAGE/unpack"
  find . -exec touch -h -d "@$STAMP" {} +
  tar --sort=name --mtime="@$STAMP" --owner=0 --group=0 --numeric-owner -cf - ricemathgum | gzip -n -9 >"$OUT/$NAME"
)

SIZE="$(stat -c %s "$OUT/$NAME")"
[ "$SIZE" -le "$MAX_BYTES" ] || { echo "build_cran: $NAME is $SIZE bytes, more than 10 MB" >&2; exit 1; }
echo "build_cran: $OUT/$NAME ($SIZE bytes)"

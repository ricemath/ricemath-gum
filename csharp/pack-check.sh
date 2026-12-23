#!/usr/bin/env bash
# Packs RiceMath.Gum for this platform into target/csharp/pkg, then builds and runs the replay
# against that package from the local folder only. No library variable is set. Offline.
# GUM_TEST_ONLY=1 skips the pack and tests the package already in target/csharp/pkg; GUM_REQUIRED_RIDS names the RIDs it must hold.
# Usage: pack-check.sh [RUNTIMES_DIR]   (RUNTIMES_DIR holds runtimes/<rid>/native; default: staged from target/release)
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { printf "csharp: required tool dotnet is not installed\n" >&2; exit 1; }
VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
[ -n "$VERSION" ] || { printf "pack-check: no version in Cargo.toml\n" >&2; exit 1; }
PKG="$PWD/target/csharp/pkg"
if [ "${GUM_TEST_ONLY:-}" != 1 ]; then
  RUNTIMES="${1:-}"
  if [ -z "$RUNTIMES" ]; then
    case "$(uname -s)-$(uname -m)" in
      Linux-x86_64) RID=linux-x64; FILE=libricemath_gum_capi.so ;;
      Linux-aarch64) RID=linux-arm64; FILE=libricemath_gum_capi.so ;;
      Darwin-x86_64) RID=osx-x64; FILE=libricemath_gum_capi.dylib ;;
      Darwin-arm64) RID=osx-arm64; FILE=libricemath_gum_capi.dylib ;;
      *) printf "pack-check: unsupported platform\n" >&2; exit 1 ;;
    esac
    RUNTIMES="$PWD/target/csharp/runtimes"
    mkdir -p "$RUNTIMES/runtimes/$RID/native"
    cp "target/release/$FILE" "$RUNTIMES/runtimes/$RID/native/$FILE"
  fi
  dotnet pack csharp/src/RiceMath.Gum.csproj -nologo -c Release -p:Version="$VERSION" -p:GumRuntimes="$RUNTIMES/" -o "$PKG"
fi
NUPKG="$PKG/RiceMath.Gum.$VERSION.nupkg"
[ -f "$NUPKG" ] || { printf "pack-check: %s is missing; the package version is not the Cargo.toml version\n" "$NUPKG" >&2; exit 1; }
python3 -I csharp/check_package.py "$NUPKG" "$VERSION" ${GUM_REQUIRED_RIDS:-}
unset RICEMATH_GUM_LIB
# A fresh package cache per package content, so a stale cached copy of the same version is never used.
CACHE="$PWD/target/csharp/packages/$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest()[:16])' "$NUPKG")"
dotnet build csharp/package-tests/RiceMath.Gum.PackageTests.csproj -nologo -warnaserror -p:GumVersion="$VERSION" -p:GumPackages="$PKG" -p:RestorePackagesPath="$CACHE"
RUN=(dotnet target/csharp/bin/RiceMath.Gum.PackageTests/Debug/net10.0/RiceMath.Gum.PackageTests.dll)
if command -v timeout >/dev/null 2>&1; then timeout 55 "${RUN[@]}"; else "${RUN[@]}"; fi

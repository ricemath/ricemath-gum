#!/usr/bin/env bash
# Packs RiceMath.Gum for this platform into target/csharp/pkg, then builds and runs the replay
# against that package from the local folder only. No library variable is set. Offline.
# Usage: pack-check.sh [RUNTIMES_DIR]   (RUNTIMES_DIR holds runtimes/<rid>/native; default: staged from target/release)
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { printf "csharp: required tool dotnet is not installed\n" >&2; exit 1; }
VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
[ -n "$VERSION" ] || { printf "pack-check: no version in Cargo.toml\n" >&2; exit 1; }
PKG="$PWD/target/csharp/pkg"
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
mkdir -p "$PKG"
dotnet pack csharp/src/RiceMath.Gum.csproj -nologo -c Release -p:Version="$VERSION" -p:GumRuntimes="$RUNTIMES/" -o "$PKG"
NUPKG="$PKG/RiceMath.Gum.$VERSION.nupkg"
[ -f "$NUPKG" ] || { printf "pack-check: %s is missing; the package version is not the Cargo.toml version\n" "$NUPKG" >&2; exit 1; }
NUSPEC=$(unzip -p "$NUPKG" RiceMath.Gum.nuspec)
for field in "<version>$VERSION</version>" '<license type="expression">MIT OR Apache-2.0</license>' '<readme>README.md</readme>' '<repository type="git" url="https://github.com/ricemath/ricemath-gum"' '<projectUrl>https://ricemath.com/</projectUrl>'; do
  printf '%s' "$NUSPEC" | grep -qF "$field" || { printf "pack-check: nuspec lacks %s\n" "$field" >&2; exit 1; }
done
if printf '%s' "$NUSPEC" | grep -q '<dependency '; then printf "pack-check: the package has a dependency\n" >&2; exit 1; fi
unzip -l "$NUPKG" | grep -q ' runtimes/[a-z0-9-]*/native/' || { printf "pack-check: no native library in the package\n" >&2; exit 1; }
unzip -l "$NUPKG" | grep -q 'lib/net10.0/RiceMath.Gum.xml' || { printf "pack-check: no XML documentation in the package\n" >&2; exit 1; }
unset RICEMATH_GUM_LIB
# A fresh package cache per package content, so a stale cached copy of the same version is never used.
CACHE="$PWD/target/csharp/packages/$(sha256sum "$NUPKG" | cut -c1-16)"
dotnet build csharp/package-tests/RiceMath.Gum.PackageTests.csproj -nologo -warnaserror -p:GumVersion="$VERSION" -p:GumPackages="$PKG" -p:RestorePackagesPath="$CACHE"
timeout 55 dotnet target/csharp/bin/RiceMath.Gum.PackageTests/Debug/net10.0/RiceMath.Gum.PackageTests.dll

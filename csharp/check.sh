#!/usr/bin/env bash
# Builds the C# binding with warnings as errors, checks the format and runs the console tests.
# Run after the C library is built (target/release). Offline: no package source.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { printf "csharp: required tool dotnet is not installed\n" >&2; exit 1; }
LIB="$PWD/target/release/libricemath_gum_capi.so"
[ -f "$LIB" ] || LIB="$PWD/target/release/libricemath_gum_capi.dylib"
dotnet build csharp/tests/RiceMath.Gum.Tests.csproj -nologo -warnaserror
dotnet format csharp/tests/RiceMath.Gum.Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Gum.csproj --verify-no-changes --no-restore
export RICEMATH_GUM_LIB="$LIB"
timeout 55 dotnet target/csharp/bin/RiceMath.Gum.Tests/Debug/net10.0/RiceMath.Gum.Tests.dll

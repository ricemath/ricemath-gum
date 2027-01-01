set -euo pipefail

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

for pair in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  set -- $pair
  folder=$1
  tool=$2
  output="$PWD/target/language-gate-tools/$folder.out"
  status=0
  PATH="$bin" bash "$PWD/$folder/gate.sh" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    printf 'language gate tool check failed for %s (status %s)\n' "$folder" "$status" >&2
    cat "$output" >&2
    exit 1
  fi
done

if grep -nE 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo 'language gate scripts contain a skipped check' >&2
  exit 1
fi

printf 'language gate missing-tool checks passed\n'

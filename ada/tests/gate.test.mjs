import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
import test from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const block = gate.split("# ADA GATE BEGIN\n")[1].split("# ADA GATE END")[0];

test("Given no gprbuild, when Ada steps run, then all skip and finish green", () => {
  const output = execFileSync(
    "bash",
    [
      "-c",
      `set -euo pipefail
step() { :; }
fail() { exit 1; }
command() {
  if [ "$1" = -v ] && [ "$2" = gprbuild ]; then return 1; fi
  builtin command "$@"
}
${block}
printf 'GATE GREEN\\n'`,
    ],
    { encoding: "utf8", timeout: 1000 },
  );
  assert.deepEqual(output.trim().split("\n"), [
    "SKIPPED: gprbuild",
    "SKIPPED: gnatformat",
    "SKIPPED: gnatcheck",
    "SKIPPED: gnatprove",
    "SKIPPED: AUnit",
    "GATE GREEN",
  ]);
});

test("Given build projects, when paths are read, then output is outside ada", () => {
  const project = readFileSync("ada/ricemath_gum.gpr", "utf8");
  assert.match(project, /external \("ADA_BUILD_ROOT", Ricemath_Gum'Project_Dir & "\.\.\/target\/ada"\)/);
  assert.match(block, /ADA_BUILD_ROOT="\$PWD\/target\/ada"/);
  assert.match(block, /\[ "\$ada_before" = "\$ada_after" \]/);
});

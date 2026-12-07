// Check the public value declarations and every callable precision member.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import * as api from "../js/gum.js";

const source = await readFile(new URL("../js/gum.js", import.meta.url), "utf8");
const types = await readFile(new URL("../js/gum.d.ts", import.meta.url), "utf8");
const pkg = JSON.parse(await readFile(new URL("../js/package.json", import.meta.url), "utf8"));
const names = (text, pattern) => [...text.matchAll(pattern)].map(match => match[1]).sort();
const values = /\bexport\s+(?:async\s+)?(?:const|let|var|function|class)\s+(\w+)/g;
assert.doesNotMatch(source, /\bexport\s*(?:\{|default\b)/);
assert.deepEqual(names(source, values), Object.keys(api).sort(), "JavaScript value exports");
assert.deepEqual(names(types, values), Object.keys(api).sort(), "declaration value exports");
assert.equal(pkg.private, undefined, "package is publishable (no private key)");
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, `${key} must be empty`);
}
const module = await api.load(await readFile(process.argv[2] ?? "target/wasm/ricemath_gum_wasm.wasm"));
const functions = types.match(/export interface Functions\s*\{([^}]+)\}/)?.[1];
assert.ok(functions, "Functions interface is present");
const members = names(functions, /^\s*(\w+)\s*\(/gm);
assert.deepEqual(members, Object.keys(module.f64).sort(), "Functions equals f64 members");
assert.deepEqual(members, Object.keys(module.f32).sort(), "Functions equals f32 members");
console.log(`types check: ${Object.keys(api).length} value exports, ${members.length} precision members`);

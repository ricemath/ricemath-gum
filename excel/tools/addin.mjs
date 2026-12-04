import {
  readFileSync,
  writeFileSync,
  readdirSync,
  mkdirSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { dirname, resolve, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: type.includes("|") ? "any" : type.replaceAll("[]", ""),
  dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    const aliases = Object.fromEntries(
      [...source.matchAll(/type (\w+) = ([\w[\]]+);/g)].map((m) => [m[1], m[2]]),
    );
    for (const match of source.matchAll(
      /\/\*\*((?:(?!\*\/)[\s\S])*?)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*([\w[\]()| \t]+)\s*\{/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = match[3]
        .split(",")
        .filter((p) => p.trim())
        .map((p) => {
          const [name, declared] = p.trim().split(/\s*:\s*/);
          const type = aliases[declared] ?? declared;
          const text = new RegExp(`@param\\s+${name}\\b([^@]*)`).exec(doc)?.[1].trim();
          if (!text) fail(`${id}: missing @param ${name} text`);
          if (!/^(number|string|boolean)(\[\]\[\])?$/.test(type))
            fail(`${id}: unsupported type ${type}`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({
        id,
        name: id,
        description,
        parameters,
        result: shape(aliases[match[4]] ?? match[4]),
      });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata(),
    text = `${JSON.stringify(data, null, 2)}\n`;
  const path = resolve(root, "excel/generated/functions.json");
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
    return;
  }
  const actual = readFileSync(path, "utf8").split("\n"),
    expected = text.split("\n");
  const line = expected.findIndex((value, i) => value !== actual[i]);
  if (line < 0 && expected.length === actual.length) return;
  const index = line < 0 ? expected.length : line;
  const id = /"id": "([^"]+)"/g;
  const ids = [
    ...expected
      .slice(0, index + 1)
      .join("\n")
      .matchAll(id),
  ];
  fail(`${ids.at(-1)?.[1] ?? "functions.json"}: differs at line ${index + 1}`);
}
// Parse the manifest's XML subset without an SDK, rejecting unmatched markup and attributes.
function xml(text) {
  const stack = [],
    nodes = [];
  let position = 0;
  for (const match of text.matchAll(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<([^<>]+)>/g)) {
    const content = text.slice(position, match.index);
    if (content.includes("<") || /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-f]+;)/i.test(content))
      fail("Invalid XML text");
    position = match.index + match[0].length;
    if (!match[1]) continue;
    const tag = match[1];
    if (tag.startsWith("/")) {
      const node = stack.pop();
      if (!node || node.name !== tag.slice(1).trim()) fail("Invalid XML closing tag");
      node.text = text.slice(node.start, match.index).trim();
      continue;
    }
    const name = /^[\w:.-]+/.exec(tag)?.[0];
    if (!name) fail("Invalid XML element");
    let rest = tag.slice(name.length).replace(/\/$/, "");
    const attrs = {};
    while (rest.trim()) {
      const attr = /^\s+([\w:.-]+)\s*=\s*(["'])([^<>]*?)\2/.exec(rest);
      if (!attr || Object.hasOwn(attrs, attr[1])) fail("Invalid XML attribute");
      attrs[attr[1]] = attr[3];
      rest = rest.slice(attr[0].length);
    }
    const node = { name, attrs, start: position, text: "", parent: stack.at(-1) };
    nodes.push(node);
    if (!tag.endsWith("/")) stack.push(node);
  }
  if (stack.length || text.slice(position).trim() || nodes.filter((n) => !n.parent).length !== 1)
    fail("Invalid XML document");
  return nodes;
}
const resources = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/src/register.js": "excel/src/register.js",
  "excel/generated/functions.json": "excel/generated/functions.json",
};
function checkManifest() {
  const nodes = xml(read("excel/manifest.xml"));
  const value = (name) => nodes.find((n) => n.name === name)?.text;
  if (!/^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/i.test(value("Id") ?? ""))
    fail("Invalid manifest GUID Id");
  if (value("Version") !== `${JSON.parse(read("excel/package.json")).version}.0`)
    fail("Invalid manifest Version");
  const strings = nodes.filter((n) => n.name === "bt:String");
  const ns = nodes.find((n) => n.name === "Namespace")?.attrs.resid;
  if (!ns || !strings.some((n) => n.attrs.id === ns && n.attrs.DefaultValue === "GUM"))
    fail("Invalid function namespace");
  const urls = nodes
    .flatMap((n) => [n.attrs.DefaultValue, n.name === "bt:Url" ? n.attrs.DefaultValue : undefined])
    .filter((v) => v?.startsWith("https://"));
  for (const url of urls) {
    const parsed = new URL(url),
      path = parsed.pathname.slice(1);
    if (parsed.origin !== "https://localhost:3000" || !Object.hasOwn(resources, path))
      fail(`Missing build resource: ${url}`);
    const source = resources[path].replace(/register\.js$/, "register.ts");
    if (!existsSync(resolve(root, source))) fail(`Missing build resource: ${source}`);
  }
  for (const n of nodes.filter((n) => n.attrs.resid)) {
    if (!nodes.some((r) => r.attrs.id === n.attrs.resid))
      fail(`Missing manifest resource: ${n.attrs.resid}`);
  }
  return nodes;
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const dest = resolve(out);
  mkdirSync(dest, { recursive: true });
  execFileSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  const files = [
    "wasm/js/gum.js",
    "wasm/js/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ];
  for (const file of files) {
    const path = resolve(dest, file);
    mkdirSync(dirname(path), { recursive: true });
    copyFileSync(resolve(root, file), path);
  }
  const wasm = resolve(root, "target/wasm/ricemath_gum_wasm.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, resolve(dest, "excel/src/ricemath_gum_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built; ricemath_gum_wasm.wasm");
  for (const path of Object.keys(resources))
    if (!existsSync(resolve(dest, path)))
      fail(`Missing built manifest file: ${relative(root, path)}`);
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Unexpected arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build" && arg) build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}

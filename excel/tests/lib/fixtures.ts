import { readFile } from "node:fs/promises";

export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export function number(word: string): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${word}`));
  return view.getFloat64(0);
}

export function words(field: string): string[] {
  return field === "-" ? [] : field.split(",");
}

export async function fixtures(path: URL | string): Promise<string[][]> {
  return (await readFile(path, "utf8"))
    .split(/\r?\n/)
    .filter((line): boolean => line.length > 0 && !line.startsWith("#"))
    .map((line): string[] => line.split("\t"));
}

export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_GUM_RESULTS;
  if (!path) throw new Error("RICEMATH_GUM_RESULTS must name the native results file");
  return (await fixtures(path)).filter((row): boolean => row[0] === "R" && row[1] === "f64");
}

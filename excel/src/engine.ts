import { GumError } from "../../wasm/js/gum.js";
import type { GumModule } from "../../wasm/js/gum.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: GumModule | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: GumModule): void {
  current = value;
}

export function engine(): GumModule {
  if (!current) throw new Error("GUM engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof GumError)) throw error;
    const code = error.code === "invalid_input" || error.code === "no_value" ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}

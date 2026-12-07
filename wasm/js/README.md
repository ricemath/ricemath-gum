# @ricemath/gum

Measurement uncertainty (GUM and Monte Carlo) in WebAssembly. This package is a thin JavaScript
wrapper of the `ricemath-gum` WebAssembly module; the module does every computation.

## Install

```sh
npm install @ricemath/gum
```

Node 22 or later. The package holds `gum.wasm`; `load()` with no argument loads it.

## Example (Node)

```js
import { load } from '@ricemath/gum';

// load() reads the gum.wasm file packaged next to gum.js.
const gum = await load();
console.log(gum.version);

// Expanded uncertainty U = k u_c for u_c = 0.1, coverage probability 0.95, 9 degrees of freedom.
const U = gum.f64.expandedUncertainty(0.1, 0.95, 9);
console.log(U);
```

`load(bytes)` also accepts your own bytes or a compiled `WebAssembly.Module`.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-gum-rust/blob/main/docs/wasm.md) for the
functions, the errors and the browser use.

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).

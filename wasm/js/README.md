# @ricemath/ht-hx

Heat exchanger calculations (effectiveness, NTU, LMTD, correction factor, rating and sizing) as a WebAssembly
module with a small JavaScript wrapper. The wrapper computes nothing: every number comes from the module, which
is built from the Rust crate `ricemath-ht-hx`. Node 22 or later, or a browser.

```sh
npm install @ricemath/ht-hx
```

```js
import { HtHxError, load } from '@ricemath/ht-hx';

const m = await load(); // loads the ht-hx.wasm file of the package
console.log(m.f64.counterflowEffectiveness(2, 0.5));
try {
  m.f64.counterflowEffectiveness(-1, 0.5);
} catch (e) {
  if (e instanceof HtHxError) console.log(e.code, e.input);
}
```

`load(bytes)` also takes the module bytes or a compiled `WebAssembly.Module`. The full API (all functions,
`f64` and `f32`, `call(name, args)`, status codes) is in
[docs/wasm.md](https://github.com/ricemath/ricemath-ht-hx-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

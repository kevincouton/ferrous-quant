#!/usr/bin/env bash
# Rebuild the browser lab's WebAssembly module from crates/quant-risk/src/lib.rs
# and run a native + Node verification before publishing to docs/assets/lab.wasm.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

cargo test --manifest-path tools/lab-wasm/Cargo.toml --offline || cargo test --manifest-path tools/lab-wasm/Cargo.toml
cargo build --release --target wasm32-unknown-unknown --manifest-path tools/lab-wasm/Cargo.toml --offline \
  || cargo build --release --target wasm32-unknown-unknown --manifest-path tools/lab-wasm/Cargo.toml

mkdir -p docs/assets
cp tools/lab-wasm/target/wasm32-unknown-unknown/release/ferrous_lab_wasm.wasm docs/assets/lab.wasm

node -e '
const fs = require("fs");
(async () => {
  const bytes = fs.readFileSync("docs/assets/lab.wasm");
  const { instance } = await WebAssembly.instantiate(bytes, {});
  for (const scen of [0, 1, 2, 3]) {
    const inPtr = instance.exports.lab_input_ptr();
    const params = [42, 252, 0.1, 0.2, 0.0015, 20, 100, 0.03, 0.95, scen];
    new Float64Array(instance.exports.memory.buffer, inPtr, params.length).set(params);
    const outPtr = instance.exports.lab_run(inPtr, params.length);
    const out = new Float64Array(instance.exports.memory.buffer, outPtr, 24);
    if (out[0] !== 252 || !(out[1] > 0) || !(out[4] >= 0) || !(out[4] < 1) || !(out[12] >= 0 && out[12] < 1)) {
      throw new Error("unexpected wasm output for scenario " + scen + ": " + out);
    }
  }
  console.log("WASM smoke test OK across all 4 scenarios —", bytes.length, "bytes");
})().catch(e => { console.error(e); process.exit(1); });
'

# rust-picomatch

Rust port of [micromatch/picomatch](https://github.com/micromatch/picomatch) with full API parity.

## Project Structure

```
rust-picomatch/
├── Cargo.toml                 # workspace root
├── crates/
│   └── picomatch/             # Rust crate
│       ├── src/               # core implementation (parse/scan/picomatch/utils/constants)
│       └── tests/             # auto-converted tests from original JS (~7,700 assertions)
└── packages/
    └── picomatch/             # Node.js npm package (napi-rs)
        ├── index.js           # CJS entry
        ├── index.mjs          # ESM entry
        └── src/lib.rs         # napi-rs bindings
```

## Status

- `cargo test` all green (0 failures)
- Published to npm: `picomatch-rs@0.1.0`
- Supports CJS (`require`) and ESM (`import`)
- Current platform binary: `darwin-arm64` only

## Quick Start

### Rust

```rust
use rust_picomatch::is_match;
assert!(is_match("foo/bar", "foo/*", None));
```

### Node.js (CJS)

```js
const pm = require('picomatch-rs');
pm.isMatch('foo/bar', 'foo/*'); // true
```

### Node.js (ESM)

```js
import { isMatch } from 'picomatch-rs';
isMatch('foo/bar', 'foo/*'); // true
```

## Development

```bash
# Run Rust tests
cargo test -p rust-picomatch

# Build Node.js native addon
cargo build -p picomatch-node --release

# Publish npm package
cd packages/picomatch && npm publish --access public --ignore-scripts
```

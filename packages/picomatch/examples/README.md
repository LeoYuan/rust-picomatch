# picomatch-rs Examples

These examples demonstrate that `picomatch-rs` is a drop-in Rust replacement for the original `picomatch`.

## Prerequisites

```bash
npm install picomatch   # original JS implementation for comparison
```

## Run

```bash
node 01-basic-compare.mjs   # isMatch behavior comparison
node 02-matcher-reuse.mjs   # precompiled matcher reuse
node 03-make-re.mjs         # inspect compiled regex sources
node 04-scan.mjs            # scan() base/glob extraction
node 05-benchmark.mjs       # simple performance benchmark
```

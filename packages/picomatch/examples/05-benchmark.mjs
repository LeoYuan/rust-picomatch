// 简单性能对比
// 运行: node 05-benchmark.mjs

import pm from 'picomatch';
import pmRs from '../index.mjs';

const patterns = ['src/**/*.ts', '*.js', 'a/**/b/*.md'];
const inputs = Array.from({ length: 10000 }, (_, i) => `src/utils/file${i}.ts`);

function bench(name, fn) {
  const start = performance.now();
  fn();
  const end = performance.now();
  console.log(`${name}: ${(end - start).toFixed(2)}ms`);
}

console.log('=== Benchmark: 10,000 matches x 3 patterns ===\n');

// 预编译 matcher
const matchersNative = patterns.map(p => pm(p));
const matchersRust = patterns.map(p => pmRs.picomatch(p));

bench('picomatch   (precompiled)', () => {
  for (const input of inputs) {
    for (const m of matchersNative) m(input);
  }
});

bench('picomatch-rs (precompiled)', () => {
  for (const input of inputs) {
    for (const m of matchersRust) m(input);
  }
});

bench('picomatch   (isMatch each call)', () => {
  for (const input of inputs) {
    for (const p of patterns) pm.isMatch(input, p);
  }
});

bench('picomatch-rs (isMatch each call)', () => {
  for (const input of inputs) {
    for (const p of patterns) pmRs.isMatch(input, p);
  }
});

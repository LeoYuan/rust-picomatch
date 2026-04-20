// 基础用法对比：原版 picomatch vs Rust 版 picomatch-rs
// 运行: node 01-basic-compare.mjs

import pm from 'picomatch';
import pmRs from '../index.mjs';

const testCases = [
  { input: 'foo/bar', pattern: 'foo/*' },
  { input: 'src/utils/index.ts', pattern: 'src/**/*.ts' },
  { input: 'a/b/c/d', pattern: 'a/**/d' },
  { input: '.hidden', pattern: '*', options: { dot: true } },
  { input: 'test.spec.js', pattern: '*.test.js' },
  { input: 'CHANGELOG.md', pattern: '*.md' },
];

console.log('=== Basic Compare: picomatch vs picomatch-rs ===\n');

for (const tc of testCases) {
  const opts = tc.options || {};
  const native = pm.isMatch(tc.input, tc.pattern, opts);
  const rust = pmRs.isMatch(tc.input, tc.pattern, opts);
  const aligned = native === rust ? '✅' : '❌';

  console.log(`${aligned} input="${tc.input}" pattern="${tc.pattern}"`);
  console.log(`   picomatch: ${native} | picomatch-rs: ${rust}\n`);
}

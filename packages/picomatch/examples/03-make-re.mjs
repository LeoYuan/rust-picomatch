// makeRe: 查看 glob 编译后的正则表达式
// 运行: node 03-make-re.mjs

import pm from 'picomatch';
import pmRs from '../index.mjs';

const patterns = [
  '*.js',
  'src/**/*.ts',
  '+(a|aa)',
  'foo/{a,b}/*.js',
];

console.log('=== makeRe Comparison ===\n');

for (const p of patterns) {
  const nativeRe = pm.makeRe(p);
  const rustSource = pmRs.makeRe(p);

  console.log(`pattern: ${p}`);
  console.log(`  picomatch:    ${nativeRe.source}`);
  console.log(`  picomatch-rs: ${rustSource?.source || 'null'}`);
  console.log();
}

// scan: 提取 base 路径和 glob 部分
// 运行: node 04-scan.mjs

import pm from 'picomatch';
import pmRs from '../index.mjs';

const inputs = [
  './foo/bar/*.js',
  'src/**/*',
  '!(foo)*',
  'a/b/{c,d}/e',
];

console.log('=== scan() Comparison ===\n');

for (const input of inputs) {
  const native = pm.scan(input);
  const rust = pmRs.scan(input);

  console.log(`input: ${input}`);
  console.log(`  picomatch:    base="${native.base}" glob="${native.glob}" isGlob=${native.isGlob}`);
  console.log(`  picomatch-rs: base="${rust.base}" glob="${rust.glob}" isGlob=${rust.isGlob}`);
  console.log();
}

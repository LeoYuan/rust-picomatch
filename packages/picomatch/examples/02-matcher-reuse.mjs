// 复用 matcher 函数（预编译场景）
// 运行: node 02-matcher-reuse.mjs

import pm from 'picomatch';
import pmRs from '../index.mjs';

const files = [
  'src/index.ts',
  'src/utils/helper.ts',
  'src/utils/deep/nested.ts',
  'tests/index.test.ts',
  'README.md',
  '.gitignore',
];

// 原版
const isTs = pm('src/**/*.ts');
const isTest = pm('*.test.ts');

// Rust 版
const isTsRs = pmRs.picomatch('src/**/*.ts');
const isTestRs = pmRs.picomatch('*.test.ts');

console.log('=== Matcher Reuse Demo ===\n');
console.log('Files:', files.join(', '), '\n');

console.log('picomatch   src/**/*.ts:', files.filter(isTs));
console.log('picomatch   *.test.ts: ', files.filter(isTest));
console.log();
console.log('picomatch-rs src/**/*.ts:', files.filter(isTsRs));
console.log('picomatch-rs *.test.ts: ', files.filter(isTestRs));

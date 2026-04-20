import pm, { isMatch, makeRe, parse, scan, picomatch } from './index.mjs';
import assert from 'assert';

// named imports
assert.strictEqual(isMatch('foo', 'foo'), true);
assert.strictEqual(isMatch('foo', 'bar'), false);
assert.strictEqual(isMatch('foo', 'f*'), true);

// default import
assert.strictEqual(pm.isMatch('a/b/c', 'a/*/c'), true);
assert.strictEqual(pm.isMatch('.foo', '*.foo', { dot: true }), true);

// makeRe
const re = makeRe('f*');
assert.ok(re instanceof RegExp);
assert.strictEqual(re.test('foo'), true);

// parse
const state = parse('foo/**/*.js');
assert.strictEqual(state.input, 'foo/**/*.js');
assert.ok(state.output.includes('foo'));

// scan
const s = scan('./foo/bar/*.js');
assert.strictEqual(s.base, 'foo/bar');
assert.strictEqual(s.glob, '*.js');
assert.strictEqual(s.isGlob, true);

// picomatch matcher
const matcher = picomatch('*.js');
assert.strictEqual(matcher('foo.js'), true);

console.log('All ESM tests passed!');

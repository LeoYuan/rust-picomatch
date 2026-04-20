const assert = require('assert');
const pm = require('./index.js');

// isMatch basic
assert.strictEqual(pm.isMatch('foo', 'foo'), true);
assert.strictEqual(pm.isMatch('foo', 'bar'), false);
assert.strictEqual(pm.isMatch('foo', 'f*'), true);
assert.strictEqual(pm.isMatch('foo/bar', 'foo/*'), true);
assert.strictEqual(pm.isMatch('foo/bar/baz', 'foo/**'), true);
assert.strictEqual(pm.isMatch('a/b/c', 'a/*/c'), true);
assert.strictEqual(pm.isMatch('a/b/c', 'a/?/c'), true);
assert.strictEqual(pm.isMatch('abc', '[a-z]*'), true);

// isMatch with options
assert.strictEqual(pm.isMatch('.foo', '*.foo', { dot: true }), true);
assert.strictEqual(pm.isMatch('.foo', '*.foo', { dot: false }), false);
assert.strictEqual(pm.isMatch('FOO', 'foo', { nocase: true }), true);

// makeRe
const re = pm.makeRe('f*');
assert.ok(re instanceof RegExp);
assert.strictEqual(re.test('foo'), true);
assert.strictEqual(re.test('bar'), false);

const re2 = pm.makeRe('+(a|aa)');
assert.ok(re2 instanceof RegExp);
assert.strictEqual(re2.test('+(a|aa)'), true);
assert.strictEqual(re2.test('aa'), false);

// parse
const state = pm.parse('foo/**/*.js');
assert.strictEqual(state.input, 'foo/**/*.js');
assert.ok(state.output.includes('foo'));
assert.strictEqual(state.negated, false);

// scan
const scanned = pm.scan('./foo/bar/*.js');
assert.strictEqual(scanned.input, './foo/bar/*.js');
assert.strictEqual(scanned.base, 'foo/bar');
assert.strictEqual(scanned.glob, '*.js');
assert.strictEqual(scanned.isGlob, true);
assert.strictEqual(scanned.isGlobstar, false);

// picomatch (matcher function)
const matcher = pm.picomatch('*.js');
assert.strictEqual(matcher('foo.js'), true);
assert.strictEqual(matcher('foo.ts'), false);

console.log('All JS tests passed!');

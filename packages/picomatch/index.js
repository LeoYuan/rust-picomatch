const { platform, arch } = require('os');
const { join } = require('path');

const platformName = {
  darwin: 'darwin',
  linux: 'linux',
  win32: 'win32',
}[platform()] || platform();

const archName = {
  x64: 'x64',
  arm64: 'arm64',
  ia32: 'ia32',
}[arch()] || arch();

const addon = require(
  `./picomatch-rs.${platformName}-${archName}.node`
);

function isMatch(input, pattern, options) {
  return addon.isMatch(input, pattern, options || undefined);
}

function makeRe(pattern, options) {
  const source = addon.makeRe(pattern, options || undefined);
  if (!source) return null;
  return new RegExp(source);
}

function parse(pattern, options) {
  return addon.parse(pattern, options || undefined);
}

function scan(input, options) {
  return addon.scan(input, options || undefined);
}

function picomatch(glob, options) {
  const source = addon.makeRe(glob, options || undefined);
  if (!source) return () => false;
  const re = new RegExp(source);
  return (input) => re.test(input);
}

module.exports = {
  isMatch,
  makeRe,
  parse,
  scan,
  picomatch,
};

import { platform, arch } from 'os';
import { createRequire } from 'module';

const require = createRequire(import.meta.url);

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

const addon = require(`./picomatch-rs.${platformName}-${archName}.node`);

export function isMatch(input, pattern, options) {
  return addon.isMatch(input, pattern, options || undefined);
}

export function makeRe(pattern, options) {
  const source = addon.makeRe(pattern, options || undefined);
  if (!source) return null;
  return new RegExp(source);
}

export function parse(pattern, options) {
  return addon.parse(pattern, options || undefined);
}

export function scan(input, options) {
  return addon.scan(input, options || undefined);
}

export function picomatch(glob, options) {
  const source = addon.makeRe(glob, options || undefined);
  if (!source) return () => false;
  const re = new RegExp(source);
  return (input) => re.test(input);
}

export default { isMatch, makeRe, parse, scan, picomatch };

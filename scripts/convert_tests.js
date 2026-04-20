const fs = require('fs');
const path = require('path');

const testDir = path.join(__dirname, '..', '..', 'picomatch', 'test');
const outDir = path.join(__dirname, '..', 'tests');

if (!fs.existsSync(outDir)) fs.mkdirSync(outDir, { recursive: true });

function sanitizeIdent(name) {
  return name
    .replace(/[^a-zA-Z0-9_\u4e00-\u9fa5]/g, '_')
    .replace(/_+/g, '_')
    .replace(/^_+|_+$/g, '')
    .replace(/^[0-9]/, '_$&')
    || 'test';
}

function jsStringToRust(str) {
  return `"${str.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, '\\n').replace(/\r/g, '\\r').replace(/\t/g, '\\t')}"`;
}

function extractArgs(src, start) {
  let depth = 1;
  let inSingle = false, inDouble = false, inTemplate = false;
  let i = start;
  for (; i < src.length && depth > 0; i++) {
    const ch = src[i];
    if (inSingle) { if (ch === '\\') { i++; continue; } if (ch === "'") inSingle = false; continue; }
    if (inDouble) { if (ch === '\\') { i++; continue; } if (ch === '"') inDouble = false; continue; }
    if (inTemplate) { if (ch === '\\') { i++; continue; } if (ch === '`') inTemplate = false; continue; }
    if (ch === "'") { inSingle = true; continue; }
    if (ch === '"') { inDouble = true; continue; }
    if (ch === '`') { inTemplate = true; continue; }
    if (ch === '(' || ch === '[' || ch === '{') { depth++; continue; }
    if (ch === ')' || ch === ']' || ch === '}') { depth--; continue; }
  }
  return src.substring(start, i - 1);
}

function splitArgs(argsStr) {
  const args = [];
  let depth = 0;
  let inSingle = false, inDouble = false, inTemplate = false;
  let cur = '';
  for (let i = 0; i < argsStr.length; i++) {
    const ch = argsStr[i];
    if (inSingle) { if (ch === '\\') { cur += ch + argsStr[++i]; continue; } if (ch === "'") inSingle = false; cur += ch; continue; }
    if (inDouble) { if (ch === '\\') { cur += ch + argsStr[++i]; continue; } if (ch === '"') inDouble = false; cur += ch; continue; }
    if (inTemplate) { if (ch === '\\') { cur += ch + argsStr[++i]; continue; } if (ch === '`') inTemplate = false; cur += ch; continue; }
    if (ch === "'") { inSingle = true; cur += ch; continue; }
    if (ch === '"') { inDouble = true; cur += ch; continue; }
    if (ch === '`') { inTemplate = true; cur += ch; continue; }
    if (ch === '(' || ch === '[' || ch === '{') { depth++; cur += ch; continue; }
    if (ch === ')' || ch === ']' || ch === '}') { depth--; cur += ch; continue; }
    if (ch === ',' && depth === 0) { args.push(cur.trim()); cur = ''; continue; }
    cur += ch;
  }
  if (cur.trim()) args.push(cur.trim());
  return args;
}

function unescapeJsString(str) {
  return str
    .replace(/\\\\/g, '\x00BACKSLASH\x00')
    .replace(/\\'/g, "'")
    .replace(/\\"/g, '"')
    .replace(/\\n/g, '\n')
    .replace(/\\r/g, '\r')
    .replace(/\\t/g, '\t')
    .replace(/\\b/g, '\b')
    .replace(/\\f/g, '\f')
    .replace(/\\v/g, '\v')
    .replace(/\\0/g, '\0')
    .replace(/\x00BACKSLASH\x00/g, '\\');
}

function parseArg(arg) {
  arg = arg.trim();
  if (arg.startsWith("'") && arg.endsWith("'")) return { type: 'string', value: unescapeJsString(arg.slice(1, -1)) };
  if (arg.startsWith('"') && arg.endsWith('"')) return { type: 'string', value: unescapeJsString(arg.slice(1, -1)) };
  if (arg.startsWith('`') && arg.endsWith('`')) return { type: 'string', value: unescapeJsString(arg.slice(1, -1)) };
  if (arg === 'true') return { type: 'bool', value: true };
  if (arg === 'false') return { type: 'bool', value: false };
  if (arg === 'undefined' || arg === 'null') return { type: 'null' };
  if (/^-?\d+(\.\d+)?$/.test(arg)) return { type: 'number', value: Number(arg) };
  if (arg.startsWith('[') && arg.endsWith(']')) {
    const inner = arg.slice(1, -1);
    const items = [];
    let depth = 0;
    let cur = '';
    for (let i = 0; i < inner.length; i++) {
      const ch = inner[i];
      if (ch === '[' || ch === '(' || ch === '{') depth++;
      if (ch === ']' || ch === ')' || ch === '}') depth--;
      if (ch === ',' && depth === 0) { items.push(parseArg(cur)); cur = ''; }
      else cur += ch;
    }
    if (cur.trim()) items.push(parseArg(cur));
    return { type: 'array', value: items };
  }
  if (arg.startsWith('{') && arg.endsWith('}')) {
    try {
      const obj = eval(`(${arg})`);
      if (typeof obj === 'object' && obj !== null && !Array.isArray(obj)) {
        return { type: 'object', value: obj };
      }
    } catch {}
    return { type: 'raw', value: arg };
  }
  return { type: 'raw', value: arg };
}

function argToRustExpr(arg) {
  if (arg.type === 'string') return jsStringToRust(arg.value);
  if (arg.type === 'bool') return String(arg.value);
  if (arg.type === 'number') return String(arg.value);
  if (arg.type === 'null') return 'None';
  if (arg.type === 'array') {
    const items = arg.value.map(argToRustExpr);
    if (items.every(i => i.startsWith('"'))) {
      return `&[${items.join(', ')}]`;
    }
    return `vec![${items.join(', ')}]`;
  }
  if (arg.type === 'object') {
    // Options objects are complex and will be handled later; skip for now
    return { type: 'skip', reason: 'options object' };
  }
  return { type: 'skip', reason: `raw arg: ${arg.value}` };
}

function describeBlocks(content) {
  const blocks = [];
  const regex = /describe\s*\(\s*(['"`])(.+?)\1\s*,\s*(?:function\s*\(|\(\)\s*=>)/g;
  let m;
  while ((m = regex.exec(content)) !== null) {
    const name = m[2];
    const start = m.index + m[0].length;
    const body = extractArgs(content, start);
    blocks.push({ name, body, start: m.index, end: start + body.length + 1 });
  }
  return blocks;
}

function itBlocks(content) {
  const blocks = [];
  const regex = /it\s*\(\s*(['"`])(.+?)\1\s*,\s*(?:function\s*\(|\(\)\s*=>)/g;
  let m;
  while ((m = regex.exec(content)) !== null) {
    const name = m[2];
    const start = m.index + m[0].length;
    const body = extractArgs(content, start);
    blocks.push({ name, body, start: m.index, end: start + body.length + 1 });
  }
  return blocks;
}

function convertAssert(line) {
  // assert(isMatch(...)) / assert(!isMatch(...))
  {
    const m = line.match(/assert\s*\(\s*(!?)\s*isMatch\s*\(/);
    if (m) {
      const negated = m[1] === '!';
      const start = m.index + m[0].length;
      const argsStr = extractArgs(line, start);
      const args = splitArgs(argsStr).map(parseArg);
      const values = args.map(argToRustExpr);
      if (values.some(v => v && typeof v === 'object' && v.type === 'skip')) {
        const reason = values.find(v => v && typeof v === 'object' && v.type === 'skip').reason;
        return `// SKIP: isMatch with ${reason}`;
      }
      if (values.length === 2) {
        return negated
          ? `assert!(!is_match(${values[0]}, ${values[1]}, None));`
          : `assert!(is_match(${values[0]}, ${values[1]}, None));`;
      }
      if (values.length === 3) {
        return negated
          ? `assert!(!is_match(${values[0]}, ${values[1]}, Some(${values[2]})));`
          : `assert!(is_match(${values[0]}, ${values[1]}, Some(${values[2]})));`;
      }
      return `// SKIP: isMatch with ${values.length} args`;
    }
  }

  // assert.strictEqual(makeRe(...).source, '...')
  {
    const m = line.match(/assert\.strictEqual\s*\(\s*makeRe\s*\(/);
    if (m) {
      const start = m.index + m[0].length;
      const argsStr = extractArgs(line, start);
      const args = splitArgs(argsStr).map(parseArg);
      const values = args.map(argToRustExpr);
      const after = line.indexOf(')', m.index + m[0].length + argsStr.length);
      if (after !== -1) {
        const rest = line.substring(after + 1);
        const sm = rest.match(/\.source\s*,\s*(['"`])(.+?)\1/);
        if (sm) {
          return `assert_eq!(make_re(${values[0]}, None).unwrap().as_str(), ${jsStringToRust(sm[2])});`;
        }
      }
      return `// SKIP: makeRe source assertion`;
    }
  }

  // assert.deepStrictEqual(match(list, pattern[, opts]), expected)
  {
    const m = line.match(/assert\.deepStrictEqual\s*\(\s*match\s*\(/);
    if (m) {
      const start = m.index + m[0].length;
      const argsStr = extractArgs(line, start);
      const args = splitArgs(argsStr).map(parseArg);
      const values = args.map(argToRustExpr);
      if (values.some(v => v && typeof v === 'object' && v.type === 'skip')) {
        const reason = values.find(v => v && typeof v === 'object' && v.type === 'skip').reason;
        return `// SKIP: match_list with ${reason}`;
      }
      const closeParen = line.indexOf(')', m.index + m[0].length + argsStr.length);
      if (closeParen !== -1) {
        const rest = line.substring(closeParen + 1);
        const em = rest.match(/,\s*(\[.*?\])\s*\)/);
        if (em) {
          const expected = argToRustExpr(parseArg(em[1]));
          if (values.length >= 2) {
            return `assert_eq!(match_list(${values[0]}, ${values[1]}, None), ${expected});`;
          }
        }
      }
      return `// SKIP: match list assertion`;
    }
  }

  return null;
}

function convertBody(body, indent = 4) {
  const lines = body.split('\n');
  const out = [];
  for (let line of lines) {
    line = line.trim();
    if (!line || line.startsWith('//')) continue;

    // Handle inline assert on same line
    if (line.includes('assert(') || line.includes('assert.')) {
      const converted = convertAssert(line);
      if (converted) {
        out.push(' '.repeat(indent) + converted);
        continue;
      }
    }

    // Multi-line assert handling: try each line individually
    const converted = convertAssert(line);
    if (converted) {
      out.push(' '.repeat(indent) + converted);
      continue;
    }

    if (line.includes('const ') || line.includes('let ') || line.includes('var ')) {
      // skip variable declarations for now
      out.push(' '.repeat(indent) + `// SKIP: ${line}`);
      continue;
    }

    out.push(' '.repeat(indent) + `// SKIP: ${line}`);
  }
  return out;
}

function convertFile(jsFile) {
  const content = fs.readFileSync(jsFile, 'utf8');
  const basename = path.basename(jsFile, '.js');
  const rsFile = path.join(outDir, basename.replace(/\./g, '_') + '.rs');

  const describes = describeBlocks(content);
  const lines = [];
  lines.push('use rust_picomatch::*;');
  lines.push('');

  let hasContent = false;
  const usedNames = new Set();
  const usedModNames = new Set();

  function uniqueName(name) {
    let base = sanitizeIdent(name);
    let result = base;
    let counter = 1;
    while (usedNames.has(result)) {
      result = `${base}_${counter}`;
      counter++;
    }
    usedNames.add(result);
    return result;
  }

  function uniqueModName(name) {
    let base = sanitizeIdent(name);
    let result = base;
    let counter = 1;
    while (usedModNames.has(result)) {
      result = `${base}_${counter}`;
      counter++;
    }
    usedModNames.add(result);
    return result;
  }

  if (describes.length === 0) {
    // No describe blocks, look for top-level it blocks
    const its = itBlocks(content);
    for (const it of its) {
      const testName = uniqueName(it.name);
      lines.push(`#[test]`);
      lines.push(`fn ${testName}() {`);
      lines.push(...convertBody(it.body));
      lines.push('}');
      lines.push('');
      hasContent = true;
    }
  } else {
    for (const desc of describes) {
      const modName = uniqueModName(desc.name);
      lines.push(`mod ${modName} {`);
      lines.push('    use super::*;');
      lines.push('');

      const its = itBlocks(desc.body);
      const modUsedNames = new Set();
      function modUniqueName(name) {
        let base = sanitizeIdent(name);
        let result = base;
        let counter = 1;
        while (modUsedNames.has(result)) {
          result = `${base}_${counter}`;
          counter++;
        }
        modUsedNames.add(result);
        return result;
      }

      for (const it of its) {
        const testName = modUniqueName(it.name);
        lines.push('    #[test]');
        lines.push(`    fn ${testName}() {`);
        lines.push(...convertBody(it.body, 8));
        lines.push('    }');
        lines.push('');
        hasContent = true;
      }

      lines.push('}');
      lines.push('');
    }
  }

  if (!hasContent) {
    lines.push('// No test cases could be automatically converted from ' + path.basename(jsFile));
  }

  fs.writeFileSync(rsFile, lines.join('\n') + '\n');
  return { jsFile, rsFile, hasContent };
}

const files = fs.readdirSync(testDir).filter(f => f.endsWith('.js'));
const results = [];
for (const file of files) {
  results.push(convertFile(path.join(testDir, file)));
}

console.log('Converted files:');
for (const r of results) {
  console.log(`  ${path.basename(r.jsFile)} -> ${path.basename(r.rsFile)} (hasContent: ${r.hasContent})`);
}

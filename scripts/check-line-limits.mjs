import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const MAX_LINES = 200;
const TARGET_DIRS = [
  'daemon/src',
  'daemon/tests',
  'android-client/app/src/main/java',
  'web-studio/src',
  'scripts',
];
const EXTENSIONS = new Set(['.rs', '.java', '.ts', '.tsx', '.mjs', '.js']);

function walk(dir, results = []) {
  if (!fs.existsSync(dir)) return results;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      walk(full, results);
    } else if (EXTENSIONS.has(path.extname(entry.name))) {
      results.push(full);
    }
  }
  return results;
}

const files = TARGET_DIRS.flatMap((rel) => walk(path.join(ROOT, rel)));
const stats = files.map((file) => {
  const raw = fs.readFileSync(file, 'utf8').replace(/\r?\n$/, '');
  const lines = raw.length === 0 ? 0 : raw.split(/\r?\n/).length;
  return { file: path.relative(ROOT, file).replace(/\\/g, '/'), lines };
});

stats.sort((a, b) => b.lines - a.lines);
const violations = stats.filter((s) => s.lines > MAX_LINES);

if (violations.length > 0) {
  console.error(`Found ${violations.length} file(s) exceeding ${MAX_LINES} lines:`);
  for (const v of violations) {
    console.error(`  ${String(v.lines).padStart(4)} lines  ${v.file}`);
  }
  process.exit(1);
}

console.log(`All ${stats.length} source files are <= ${MAX_LINES} lines.`);
for (const top of stats.slice(0, 5)) {
  console.log(`  max: ${String(top.lines).padStart(4)} lines  ${top.file}`);
}

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const targets = [
  ['src/index.html', 'desktop application'],
  ['docs/index.html', 'product website'],
];

let failed = false;
for (const [relativePath, label] of targets) {
  const htmlPath = resolve(relativePath);
  const html = readFileSync(htmlPath, 'utf8');
  const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/gi)];

  if (!scripts.length) {
    console.error(`No inline JavaScript found in ${htmlPath}`);
    failed = true;
    continue;
  }

  try {
    // Compile only: this validates syntax without executing browser or Tauri APIs.
    for (const [, source] of scripts) new Function(source);
    console.log(`✓ ${label} JavaScript syntax is valid.`);
  } catch (error) {
    console.error(`JavaScript syntax error in ${htmlPath}: ${error.message}`);
    failed = true;
  }
}

if (failed) process.exit(1);

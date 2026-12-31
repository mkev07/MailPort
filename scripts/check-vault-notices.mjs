import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const resources = process.argv[2];
if (!resources) throw new Error('Usage: node scripts/check-vault-notices.mjs BUNDLE_RESOURCES');

const configDirectory = fileURLToPath(new URL('../apps/vault/src-tauri/', import.meta.url));
const config = JSON.parse(readFileSync(join(configDirectory, 'tauri.conf.json'), 'utf8'));
const notices = Object.entries(config.bundle.resources)
  .filter(([, destination]) => destination.startsWith('licenses/'));
if (!notices.length) throw new Error('No license resources configured');

for (const [source, destination] of notices) {
  const expected = readFileSync(join(configDirectory, source));
  const bundled = readFileSync(join(resources, destination));
  if (!expected.length || !expected.equals(bundled)) {
    throw new Error(`Bundle notice differs from source: ${destination}`);
  }
}
console.log(`Matched ${notices.length} bundled Vault notices to their source files.`);

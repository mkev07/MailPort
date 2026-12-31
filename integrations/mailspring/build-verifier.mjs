import { execFileSync } from 'node:child_process';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const [checkout, pin] = process.argv.slice(2);
if (process.platform !== 'darwin' || !checkout || !pin?.trim()) {
  throw new Error('Provide the prepared Mac checkout and a Vault signing requirement.');
}
const requirement = `identifier "org.mailport.vault" and (${pin})`;
execFileSync('/usr/bin/clang', [
  '-Os', '-Wall', '-Werror', '-mmacosx-version-min=13.5', '-framework', 'Security', '-framework', 'CoreFoundation',
  `-DMAILPORT_VAULT_REQUIREMENT=${JSON.stringify(requirement)}`,
  fileURLToPath(new URL('./verify-vault.c', import.meta.url)),
  '-o', join(checkout, 'app', 'mailport-verify-vault'),
], { stdio: 'inherit' });

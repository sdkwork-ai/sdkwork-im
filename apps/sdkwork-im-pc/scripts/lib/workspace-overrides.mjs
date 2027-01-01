import fs from 'node:fs';
import path from 'node:path';

/**
 * Reads workspace overrides from the repository root `pnpm-workspace.yaml`.
 *
 * pnpm 12 declares workspace overrides in `pnpm-workspace.yaml`; the former
 * `package.json#pnpm.overrides` block is no longer populated. Contract tests
 * must read the single authoritative location instead of assuming the legacy
 * manifest field.
 */
export function readWorkspaceOverrides(repoRoot) {
  const source = fs.readFileSync(path.join(repoRoot, 'pnpm-workspace.yaml'), 'utf8');
  const lines = source.split(/\r?\n/u);
  const start = lines.findIndex((line) => /^overrides:\s*$/u.test(line));
  const overrides = {};
  if (start < 0) {
    return overrides;
  }
  for (let index = start + 1; index < lines.length; index += 1) {
    const line = lines[index];
    if (/^\S/u.test(line)) {
      break;
    }
    const match = /^\s+["']?([^"':]+)["']?:\s*(.+?)\s*$/u.exec(line);
    if (match) {
      overrides[match[1]] = match[2];
    }
  }
  return overrides;
}

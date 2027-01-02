import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';

function quotePowerShellLiteral(value) {
  return `'${String(value).replaceAll("'", "''")}'`;
}

function resolveWindowsPnpmLauncher(execPath = process.execPath) {
  const nodeDir = path.dirname(path.normalize(execPath));
  const candidates = [
    path.join(nodeDir, 'node_modules', 'pnpm', 'pnpm.exe'),
    path.join(nodeDir, 'node_modules', 'pnpm', 'bin', 'pnpm.cjs'),
    path.join(nodeDir, 'pnpm.cmd'),
    path.join(nodeDir, 'pnpm.exe'),
  ];
  return candidates.find((candidate) => fs.existsSync(candidate))
    ?? path.join(nodeDir, 'node_modules', 'pnpm', 'pnpm.exe');
}

function windowsPnpmLauncherArgs(stepArgs = [], options = {}) {
  const launcher = resolveWindowsPnpmLauncher(options.execPath);
  if (launcher.toLowerCase().endsWith('.cmd')) {
    const commandLine = [
      '&',
      quotePowerShellLiteral(launcher),
      ...stepArgs.map(quotePowerShellLiteral),
    ].join(' ');
    return {
      command: 'powershell.exe',
      args: ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', commandLine],
    };
  }
  if (launcher.toLowerCase().endsWith('.cjs') || launcher.toLowerCase().endsWith('.mjs')) {
    return {
      command: options.execPath,
      args: [launcher, ...stepArgs],
    };
  }
  return {
    command: launcher,
    args: stepArgs,
  };
}

export function pnpmProcessSpec(stepArgs = [], {
  platform = process.platform,
  execPath = process.execPath,
} = {}) {
  if (platform === 'win32') {
    return windowsPnpmLauncherArgs(stepArgs, { execPath });
  }

  return {
    command: 'pnpm',
    args: stepArgs,
  };
}

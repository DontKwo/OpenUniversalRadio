// noqa: 29
import { existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
const UI_DIR = resolve(SCRIPT_DIR, '..');
const REPO_ROOT = resolve(UI_DIR, '..', '..');
const RUST_MANIFEST = join(REPO_ROOT, 'software', 'rust', 'Cargo.toml');
const IS_WINDOWS = process.platform === 'win32';
const DAEMON_BIN = join(
  REPO_ROOT,
  'software',
  'rust',
  'target',
  'release',
  IS_WINDOWS ? 'our-daemon.exe' : 'our-daemon',
);
const VITE_BIN = join(UI_DIR, 'node_modules', 'vite', 'bin', 'vite.js');

function writeLine(text) {
  process.stdout.write(`${text}\n`);
}

function runStepSync(executable, args, cwd) {
  const result = spawnSync(executable, args, {
    cwd,
    stdio: 'inherit',
  });
  if (result.error) {
    throw result.error;
  }
  if (result.status !== 0) {
    throw new Error(`Command failed (${result.status}): ${executable} ${args.join(' ')}`);
  }
}

function runNpmSync(npmArgs, cwd) {
  const npmCli = join(dirname(process.execPath), 'node_modules', 'npm', 'bin', 'npm-cli.js');
  if (existsSync(npmCli)) {
    runStepSync(process.execPath, [npmCli, ...npmArgs], cwd);
    return;
  }
  runStepSync(IS_WINDOWS ? 'npm.cmd' : 'npm', npmArgs, cwd);
}

function ensureBuildArtifacts(forceBuild) {
  const uiDistIndex = join(UI_DIR, 'dist', 'index.html');
  if (!existsSync(VITE_BIN)) {
    writeLine('Installing UI dependencies in software/ui...');
    runNpmSync(['install'], UI_DIR);
  }
  if (forceBuild || !existsSync(uiDistIndex)) {
    writeLine('Building Svelte web UI bundle...');
    runStepSync(process.execPath, [VITE_BIN, 'build'], UI_DIR);
  }
  if (forceBuild || !existsSync(DAEMON_BIN)) {
    writeLine('Compiling release our-daemon binary...');
    runStepSync(
      'cargo',
      ['build', '--release', '--manifest-path', RUST_MANIFEST, '--bin', 'our-daemon'],
      REPO_ROOT,
    );
  }
}

function main() {
  const flags = new Set(process.argv.slice(2));
  const buildOnly = flags.has('--build-only');
  const lanMode = flags.has('--lan');
  const devMode = flags.has('--dev');
  const selfTestMode = flags.has('--self-test');

  ensureBuildArtifacts(buildOnly);
  if (buildOnly) {
    writeLine('Build complete. Run "npm start" to launch Open Universal Radio.');
    return;
  }

  if (selfTestMode) {
    runStepSync(
      DAEMON_BIN,
      ['--self-test', '--data-dir', join(REPO_ROOT, 'data'), '--ui-dir', join(UI_DIR, 'dist')],
      REPO_ROOT,
    );
    return;
  }

  const host = lanMode ? '0.0.0.0' : '127.0.0.1';
  const port = 8080;
  const daemonArgs = [
    '--host',
    host,
    '--port',
    String(port),
    '--data-dir',
    join(REPO_ROOT, 'data'),
    '--ui-dir',
    join(UI_DIR, 'dist'),
  ];
  if (lanMode || devMode) {
    daemonArgs.push('--no-browser');
  }

  const children = [];
  const shutdownAll = () => {
    for (const childProc of children) {
      if (!childProc.killed) {
        childProc.kill('SIGTERM');
      }
    }
  };
  process.on('SIGINT', () => {
    shutdownAll();
    process.exit(0);
  });
  process.on('SIGTERM', () => {
    shutdownAll();
    process.exit(0);
  });

  if (lanMode) {
    writeLine(`Starting OUR Companion LAN host on ${host}:${port} (check terminal for LAN IP)...`);
  } else if (devMode) {
    writeLine(`Starting our-daemon (:${port}) and Vite dev server (:5173)...`);
  } else {
    writeLine(`Starting Open Universal Radio on ${host}:${port} ...`);
  }

  const daemonProc = spawn(DAEMON_BIN, daemonArgs, { cwd: REPO_ROOT, stdio: 'inherit' });
  children.push(daemonProc);

  if (devMode) {
    const viteProc = spawn(process.execPath, [VITE_BIN, '--host', '127.0.0.1'], {
      cwd: UI_DIR,
      stdio: 'inherit',
    });
    children.push(viteProc);
    viteProc.on('exit', (code) => {
      shutdownAll();
      process.exit(code ?? 0);
    });
  }

  daemonProc.on('exit', (code) => {
    shutdownAll();
    process.exit(code ?? 0);
  });
}

try {
  main();
} catch (err) {
  const message = err instanceof Error ? err.message : String(err);
  process.stderr.write(`Launcher failed: ${message}\n`);
  process.exit(1);
}

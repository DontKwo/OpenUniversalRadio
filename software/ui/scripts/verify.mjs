// noqa: 29
import { existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { homedir } from 'node:os';
import { fileURLToPath } from 'node:url';

const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
const UI_DIR = resolve(SCRIPT_DIR, '..');
const REPO_ROOT = resolve(UI_DIR, '..', '..');
const RUST_MANIFEST = join(REPO_ROOT, 'software', 'rust', 'Cargo.toml');
const FAST = process.argv.includes('--fast');
const IS_WINDOWS = process.platform === 'win32';
const NPM_CLI = join(dirname(process.execPath), 'node_modules', 'npm', 'bin', 'npm-cli.js');
const PY_PACKAGES = 'numpy,matplotlib,PIL,yaml,pydantic,pytest,playwright';
const results = [];

function compilerEnv() {
  if (!IS_WINDOWS) {
    return process.env;
  }
  const found = spawnSync('where', ['g++'], { encoding: 'utf8' }).stdout?.split(/\r?\n/)[0]?.trim();
  const pathKey = Object.keys(process.env).find((key) => key.toLowerCase() === 'path') ?? 'PATH';
  return found ? { ...process.env, [pathKey]: `${dirname(found)};${process.env[pathKey]}` } : process.env;
}

const ENV = compilerEnv();

function run(label, executable, args, cwd = REPO_ROOT) {
  process.stdout.write(`\n== ${label}\n`);
  const outcome = spawnSync(executable, args, { cwd, stdio: 'inherit', env: ENV });
  const ok = !outcome.error && outcome.status === 0;
  results.push({ label, ok });
  return ok;
}

function npm(label, npmArgs) {
  const cli = existsSync(NPM_CLI) ? [process.execPath, [NPM_CLI, ...npmArgs]] : ['npm', npmArgs];
  return run(label, cli[0], cli[1], UI_DIR);
}

function findPython() {
  const candidates = [process.env.OUR_PYTHON, 'python', 'python3', 'py'].filter(Boolean);
  const probe = `import ${PY_PACKAGES.split(',').join(',')}`;
  return candidates.find((cmd) => spawnSync(cmd, ['-c', probe], { stdio: 'ignore' }).status === 0);
}

function findToolchain() {
  const roots = [
    process.env.ADT_ROOT,
    join(REPO_ROOT, '.toolchain', 'ai-dev-tools'),
    join(homedir(), 'projects', 'ai-dev-tools'),
  ].filter(Boolean);
  return roots.find((root) => existsSync(join(root, 'scripts', 'ai_linter.py')));
}

function runCpp() {
  const common = ['-std=c++20', '-Wall', '-Wextra', '-Werror'];
  const includes = ['-Ifirmware/lite-mcu/include', '-Ifirmware/lite-mcu/src', '-Ifirmware/lite-mcu/apps'];
  const source = 'firmware/lite-mcu/sim_host/test_firmware.cpp';
  const ext = IS_WINDOWS ? '.exe' : '';
  const boards = [[], ['-DBOARD_ESP32S3=1'], ['-DBOARD_RP2040=1']];
  boards.forEach((flags, idx) => {
    const out = join(REPO_ROOT, 'software', 'rust', 'target', `test_fw_${idx}${ext}`);
    if (run(`C++ build ${flags.join(' ') || 'default board'}`, 'g++', [...common, ...flags, ...includes, source, '-o', out])) {
      run(`C++ run ${flags.join(' ') || 'default board'}`, out, []);
    }
  });
}

npm('UI svelte-check', ['run', 'check']);
npm('UI unit tests', ['test']);
npm('UI build', ['run', 'build']);
run('Rust workspace tests', 'cargo', ['test', '--manifest-path', RUST_MANIFEST, '--workspace']);
run('Rust release daemon build', 'cargo', ['build', '--manifest-path', RUST_MANIFEST, '--release', '--bin', 'our-daemon']);
runCpp();

const python = findPython();
if (!python) {
  results.push({ label: `Python suites (need ${PY_PACKAGES}; set OUR_PYTHON)`, ok: false });
} else if (FAST) {
  run('Python suites (no E2E)', python, ['-m', 'pytest', 'tests/', '-q', '--ignore=tests/test_gui_e2e.py']);
} else {
  run('Python suites + Playwright E2E', python, ['-m', 'pytest', 'tests/', '-q']);
}

const toolchain = findToolchain();
if (toolchain) {
  const linter = join(toolchain, 'scripts', 'ai_linter.py');
  const links = join(toolchain, 'scripts', 'link_checker.py');
  run('Strict linter', 'uv', ['run', '--no-project', 'python', linter, '.', '--level', 'strict', '--full', '--no-cache']);
  run('Link check', 'uv', ['run', '--no-project', 'python', links, '.']);
} else {
  results.push({ label: 'Linter (set ADT_ROOT to ai-dev-tools checkout)', ok: false });
}

process.stdout.write('\n== Summary\n');
results.forEach((item) => process.stdout.write(`${item.ok ? 'PASS' : 'FAIL'}  ${item.label}\n`));
process.exit(results.every((item) => item.ok) ? 0 : 1);

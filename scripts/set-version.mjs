import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const semverPattern =
  /^\d+\.\d+\.\d+(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;

const version = process.argv[2];

if (!version || !semverPattern.test(version)) {
  console.error('Usage: bun run release:version <semver>');
  process.exit(1);
}

const root = resolve(process.cwd());
const packageJsonPath = resolve(root, 'package.json');
const cargoTomlPath = resolve(root, 'src-tauri/Cargo.toml');
const tauriConfigPath = resolve(root, 'src-tauri/tauri.conf.json');

/**
 * @param {unknown} value
 * @returns {value is Record<string, unknown>}
 */
function isRecord(value) {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * @param {string} path
 * @returns {Record<string, unknown>}
 */
function readJsonObject(path) {
  const source = readFileSync(path, 'utf8');
  /** @type {unknown} */
  const parsed = JSON.parse(source);

  if (!isRecord(parsed)) {
    throw new Error(`Expected JSON object in ${path}`);
  }

  return parsed;
}

function updatePackageJson() {
  const data = readJsonObject(packageJsonPath);
  data.version = version;
  writeFileSync(packageJsonPath, `${JSON.stringify(data, null, 2)}\n`, 'utf8');
}

function updateTauriConfig() {
  const data = readJsonObject(tauriConfigPath);
  data.version = version;
  writeFileSync(tauriConfigPath, `${JSON.stringify(data, null, 2)}\n`, 'utf8');
}

function updateCargoToml() {
  const source = readFileSync(cargoTomlPath, 'utf8');
  const lines = source.split('\n');
  let section = '';
  let replaced = false;

  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    const sectionMatch = line.match(/^\s*\[([^\]]+)\]\s*$/);
    if (sectionMatch) {
      section = sectionMatch[1];
      continue;
    }

    if (section === 'package' && /^\s*version\s*=\s*".*"\s*$/.test(line)) {
      lines[index] = line.replace(/^(\s*version\s*=\s*").*(")/, `$1${version}$2`);
      replaced = true;
      break;
    }
  }

  if (!replaced) {
    throw new Error('Could not update version in src-tauri/Cargo.toml [package]');
  }

  writeFileSync(cargoTomlPath, lines.join('\n'), 'utf8');
}

updatePackageJson();
updateCargoToml();
updateTauriConfig();

console.log(`Updated version to ${version} in:`);
console.log('- package.json');
console.log('- src-tauri/Cargo.toml');
console.log('- src-tauri/tauri.conf.json');

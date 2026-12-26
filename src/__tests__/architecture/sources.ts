import { readdirSync, readFileSync } from 'node:fs';

/** Generated code, and the tests themselves */
const IGNORED = /^src\/(lib\/)?paraglide\/|(^|\/)__tests__\/|\.(test|spec)\.ts$|\.d\.ts$/;

/** Every source file of the frontend, by its path from the root of the repository */
export function readSources(): Record<string, string> {
  return Object.fromEntries(
    readdirSync('src', { recursive: true, encoding: 'utf8' })
      .map((path) => `src/${path.replaceAll('\\', '/')}`)
      .filter((path) => /\.(ts|svelte)$/.test(path) && !IGNORED.test(path))
      .map((path) => [path, readFileSync(path, 'utf8')])
  );
}

import { describe, expect, it } from 'vitest';
import { readSources } from './architecture/sources';

const LANGUAGES = ['en', 'it', 'de', 'fr'] as const;

const catalogues = import.meta.glob<Record<string, unknown>>('/messages/*.json', {
  eager: true,
  import: 'default'
});
const keysOf = (language: string) =>
  Object.keys(catalogues[`/messages/${language}.json`]).filter((key) => key !== '$schema');

/** The words of a source, and the names with dots, which are read as `m['import.error.title']` */
function namesIn(source: string): string[] {
  return [
    ...(source.match(/\w+/g) ?? []),
    ...[...source.matchAll(/['"]([\w-]+(?:\.[\w-]+)+)['"]/g)].map(([, name]) => name)
  ];
}

function unusedKeys(keys: string[], code: string[]): string[] {
  const names = new Set(code.flatMap(namesIn));
  return keys.filter((key) => !names.has(key));
}

describe('messages', () => {
  it('exist in every language', () => {
    expect(Object.keys(catalogues).sort()).toEqual(
      LANGUAGES.map((language) => `/messages/${language}.json`).sort()
    );
    const english = keysOf('en').sort();
    for (const language of LANGUAGES) {
      expect(keysOf(language).sort(), language).toEqual(english);
    }
  });

  it('are all used by the app; delete an unused one from every language', () => {
    const { 'src/lib/bindings.ts': _generated, ...sources } = readSources();

    expect(Object.keys(sources).length).toBeGreaterThan(0);
    expect(unusedKeys(keysOf('en'), Object.values(sources))).toEqual([]);
  });

  it('are found under a plain name and under one with dots', () => {
    const code = ["{m.action_close()} {m['import.error.title']()}"];

    expect(
      unusedKeys(['action_close', 'action', 'import.error.title', 'import.error'], code)
    ).toEqual(['action', 'import.error']);
  });
});

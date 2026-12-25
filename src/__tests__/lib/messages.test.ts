import { describe, expect, it } from 'vitest';
import de from '../../../messages/de.json';
import en from '../../../messages/en.json';
import fr from '../../../messages/fr.json';
import italian from '../../../messages/it.json';

/** The values a text is filled with, such as `count`, in the plain texts and in the plurals */
function placeholders(text: unknown): string[] {
  const names = [...JSON.stringify(text).matchAll(/\{(\w+)\}/g)].map(([, name]) => name);
  return [...new Set(names)].sort();
}

describe.each([
  ['Italian', italian],
  ['German', de],
  ['French', fr]
])('the %s texts', (_, texts: Record<string, unknown>) => {
  it('are the same as in English', () => {
    expect(Object.keys(texts).sort()).toEqual(Object.keys(en).sort());
  });

  it('use the same values as in English', () => {
    const different = Object.entries(en)
      .filter(([key, text]) => `${placeholders(text)}` !== `${placeholders(texts[key])}`)
      .map(([key]) => key);

    expect(different).toEqual([]);
  });
});

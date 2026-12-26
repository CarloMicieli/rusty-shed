import { describe, expect, it } from 'vitest';
import { countryOptions, isCountryCode } from '#lib/utils/countries.ts';

describe('countries', () => {
  it('offers every country once, by name', () => {
    const countries = countryOptions('en');

    expect(countries).toHaveLength(249);
    expect(new Set(countries.map(({ value }) => value)).size).toBe(countries.length);
    expect(countries).toContainEqual({ value: 'DE', label: 'Germany (DE)' });
    expect(countries[0].label).toBe('Afghanistan (AF)');
  });

  it('names the countries in the language of the app', () => {
    expect(countryOptions('it')).toContainEqual({ value: 'DE', label: 'Germania (DE)' });
  });

  it.each([
    ['DE', true],
    ['de', true],
    ['SP', false],
    ['', false],
    ['Germany', false]
  ])('tells whether %s is a country: %s', (code, known) => {
    expect(isCountryCode(code)).toBe(known);
  });
});

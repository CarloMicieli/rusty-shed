import { describe, it, expect } from 'vitest';
import { generateErrorId } from '#lib/services/error-id.ts';

describe('generateErrorId', () => {
  it('returns a string matching ERR-NNNN-X format', () => {
    const id = generateErrorId();
    expect(/^ERR-\d{4}-[A-Z]$/.test(id)).toBe(true);
  });

  it('numeric segment is in range 1000–9999', () => {
    for (let i = 0; i < 100; i++) {
      const id = generateErrorId();
      const numeric = parseInt(id.slice(4, 8), 10);
      expect(numeric).toBeGreaterThanOrEqual(1000);
      expect(numeric).toBeLessThanOrEqual(9999);
    }
  });

  it('two consecutive calls return different IDs', () => {
    let differenceFound = false;
    for (let i = 0; i < 10; i++) {
      const a = generateErrorId();
      const b = generateErrorId();
      if (a !== b) {
        differenceFound = true;
        break;
      }
    }
    expect(differenceFound).toBe(true);
  });
});

import { describe, expect, it, vi } from 'vitest';

const { read } = vi.hoisted(() => ({ read: [] as string[] }));

vi.mock('#lib/paraglide/messages.js', async (importOriginal) =>
  Object.fromEntries(
    Object.keys(await importOriginal<Record<string, unknown>>()).map((key) => [
      key,
      () => {
        read.push(key);
        return key;
      }
    ])
  )
);

const schemas = import.meta.glob('/src/lib/{schemas,features/*/schemas}/*.ts', { eager: true });

describe('form schemas', () => {
  it('read no message while they load, since it would keep the language of that moment', () => {
    expect(Object.keys(schemas).length).toBeGreaterThan(0);
    expect(read).toEqual([]);
  });
});

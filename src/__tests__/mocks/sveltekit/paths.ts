import { vi } from 'vitest';

export const base = '';
export const assets = '';
export const resolve = vi.fn((path: string, params: Record<string, string> = {}) => {
  const filled = path.replace(/\[(\w+)\]/g, (segment, name: string) => params[name] ?? segment);
  return filled.startsWith('/') ? filled : `/${filled}`;
});

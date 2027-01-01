import { describe, expect, it } from 'vitest';

const files = Object.entries(
  import.meta.glob<string>('/src/lib/components/rolling-stock-symbol/symbols/**/*.svg', {
    query: '?raw',
    import: 'default',
    eager: true
  })
).map(([path, svg]) => [path.split('/symbols/')[1], svg] as const);

describe('the files of the symbols', () => {
  it('has the last resort', () => {
    expect(files.map(([name]) => name)).toContain('generic/generic-vehicle.svg');
  });

  // They become part of the page as they are
  it.each(files)('%s has only shapes, in the usual box', (_, svg) => {
    const root = new DOMParser().parseFromString(svg, 'image/svg+xml').documentElement;
    expect(root.getAttribute('viewBox')).toBe('0 0 280 60');
    const length = Number(root.getAttribute('data-length'));
    expect(length).toBeGreaterThan(0);
    expect(length).toBeLessThanOrEqual(280);

    expect([...root.children].map((child) => child.getAttribute('class'))).toEqual([
      'drawing',
      'outline'
    ]);
    const elements = [...root.querySelectorAll('*')];
    expect(elements.filter(({ tagName }) => tagName !== 'g' && tagName !== 'path')).toEqual([]);
    const allowed = ['class', 'fill', 'd', 'transform', 'stroke', 'stroke-width', 'opacity'];
    const attributes = elements.flatMap((element) => element.getAttributeNames());
    expect([...new Set(attributes)].filter((name) => !allowed.includes(name))).toEqual([]);
  });
});

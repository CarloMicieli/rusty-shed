import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, waitFor } from '@testing-library/svelte';
import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
import { clearCachedImage } from '#lib/state/image-cache.ts';

/** Reports every element as visible at once */
class VisibleObserver {
  constructor(private readonly report: IntersectionObserverCallback) {}
  observe() {
    this.report(
      [{ isIntersecting: true } as IntersectionObserverEntry],
      this as unknown as IntersectionObserver
    );
  }
  disconnect() {}
}

describe('ModelThumbnail', () => {
  beforeEach(() => {
    vi.stubGlobal('IntersectionObserver', VisibleObserver);
  });

  it('loads the image again after it was replaced or deleted', async () => {
    const load = vi.fn<(id: string) => Promise<string | null>>().mockResolvedValue('blob:first');
    const { container } = render(ModelThumbnail, { props: { modelId: 'trn:track:a:1', load } });
    const src = () => container.querySelector('img')?.getAttribute('src');
    await waitFor(() => expect(src()).toBe('blob:first'));
    expect(load).toHaveBeenCalledExactlyOnceWith('trn:track:a:1');

    load.mockResolvedValue('blob:second');
    clearCachedImage('trn:track:a:1');
    await waitFor(() => expect(src()).toBe('blob:second'));

    load.mockResolvedValue(null);
    clearCachedImage('trn:track:a:1');
    await waitFor(() => expect(src()).toBeUndefined());
    expect(container.querySelector('svg')).toBeInTheDocument();
  });
});

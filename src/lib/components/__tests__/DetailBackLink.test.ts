import { afterEach, beforeEach, describe, it, expect, vi } from 'vitest';
import { cleanup, createEvent, fireEvent, render, screen } from '@testing-library/svelte';

import DetailBackLink from '../DetailBackLink.svelte';

describe('DetailBackLink', () => {
  it('builds href with query parameters when provided', () => {
    const { container } = render(DetailBackLink, {
      props: {
        path: '/wishlists',
        ariaLabel: 'Back to wishlists',
        query: { view: 'table' }
      }
    });

    const link = container.querySelector('a');
    expect(link?.getAttribute('href')).toBe('/wishlists?view=table');
  });

  it('omits empty query values', () => {
    const { container } = render(DetailBackLink, {
      props: {
        path: '/wishlists',
        ariaLabel: 'Back to wishlists',
        query: { view: '' }
      }
    });

    const link = container.querySelector('a');
    expect(link?.getAttribute('href')).toBe('/wishlists');
  });

  describe('when clicked', () => {
    beforeEach(() => {
      cleanup();
    });

    afterEach(() => {
      vi.restoreAllMocks();
    });

    it.each([
      { case: 'returns to the origin', toOrigin: true, entries: 2, init: {}, goesBack: true },
      { case: 'opens its page without one', toOrigin: true, entries: 1, init: {}, goesBack: false },
      {
        case: 'leaves a click with a modifier key alone',
        toOrigin: true,
        entries: 2,
        init: { ctrlKey: true },
        goesBack: false
      },
      { case: 'opens its page by default', toOrigin: false, entries: 2, init: {}, goesBack: false }
    ])('$case', async ({ toOrigin, entries, init, goesBack }) => {
      const back = vi.spyOn(history, 'back').mockImplementation(() => undefined);
      vi.spyOn(history, 'length', 'get').mockReturnValue(entries);
      render(DetailBackLink, { props: { path: '/collection', ariaLabel: 'Back', toOrigin } });
      const link = screen.getByRole('link', { name: 'Back' });
      const click = createEvent.click(link, init);
      await fireEvent(link, click);

      expect(back).toHaveBeenCalledTimes(goesBack ? 1 : 0);
      expect(click.defaultPrevented).toBe(goesBack);
    });
  });
});

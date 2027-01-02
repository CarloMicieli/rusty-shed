import { render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import type { WishlistItem } from '#lib/bindings.ts';
import WishlistPrioritySplit from '../WishlistPrioritySplit.svelte';

vi.mock('#lib/state/regional.svelte.ts', () => ({
  regionalManager: {
    formatCurrencyWith: (cents: number, currency: string) => `${currency} ${cents / 100}`
  }
}));

const item = (priority: string, amount: number | null, currency = 'EUR') =>
  ({
    priority,
    desiredPrice: amount === null ? null : { amount, currency }
  }) as unknown as WishlistItem;

const parts = (container: HTMLElement) =>
  [...container.querySelectorAll<HTMLElement>('[data-priority]')].map((part) => [
    part.dataset.priority,
    part.style.flexGrow
  ]);

describe('WishlistPrioritySplit', () => {
  it('splits the amount by priority', () => {
    const { container } = render(WishlistPrioritySplit, {
      items: [item('HIGH', 10000), item('LOW', 5000), item('HIGH', 20000), item('NORMAL', null)]
    });
    expect(screen.getAllByRole('listitem').map((entry) => entry.textContent)).toEqual([
      expect.stringContaining('EUR 300'),
      expect.stringContaining('—'),
      expect.stringContaining('EUR 50')
    ]);
    expect(parts(container)).toEqual([
      ['HIGH', '30000'],
      ['LOW', '5000']
    ]);
  });

  it('gives each currency its own bar', () => {
    const { container } = render(WishlistPrioritySplit, {
      items: [item('HIGH', 10000), item('HIGH', 7000, 'CHF')]
    });
    expect(screen.getByText('EUR 100 + CHF 70')).toBeInTheDocument();
    expect(parts(container)).toEqual([
      ['HIGH', '10000'],
      ['HIGH', '7000']
    ]);
  });

  it('shows nothing without prices', () => {
    render(WishlistPrioritySplit, { items: [item('HIGH', null)] });
    expect(screen.queryByRole('list')).not.toBeInTheDocument();
  });
});

import { render, screen, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import type { WishlistItemView } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import WishlistItems from '../WishlistItems.svelte';

vi.mock('#lib/bindings.ts', () => ({
  commands: { getImage: vi.fn().mockResolvedValue(null) }
}));

const item = (id: string, priority: string) =>
  ({
    id,
    railwayModelId: id,
    railwayModel: { manufacturer: 'Roco', productCode: id, description: `Model ${id}` },
    priority,
    status: 'WANTED',
    desiredPrice: null,
    purchasedPrice: null,
    trackedPrices: []
  }) as unknown as WishlistItemView;

const items = [item('a', 'HIGH'), item('b', 'LOW'), item('c', 'LOW')];

describe('WishlistItems', () => {
  it('has a section for each priority with models', () => {
    render(WishlistItems, { items, wishlistId: 'wl-1', byPriority: true });

    expect(screen.getAllByRole('region')).toHaveLength(2);
    const high = screen.getByRole('region', { name: m.wishlist_item_card_high_priority() });
    expect(within(high).getAllByRole('link')).toHaveLength(1);
    const low = screen.getByRole('region', { name: m.wishlist_item_card_low_priority() });
    expect(within(low).getAllByRole('link')).toHaveLength(2);
  });

  it('is one list otherwise', () => {
    render(WishlistItems, { items, wishlistId: 'wl-1' });
    expect(screen.queryByRole('region')).not.toBeInTheDocument();
    expect(screen.getAllByRole('link')).toHaveLength(3);
  });
});

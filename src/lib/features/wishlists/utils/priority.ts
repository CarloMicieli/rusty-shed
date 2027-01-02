import type { WishlistPriority } from '#lib/bindings.ts';
import type { MenuChoice } from '#lib/components/ActionMenu.svelte';
import * as m from '#lib/paraglide/messages.js';

/** From the first to buy to the last, with the colour each has on the page */
export const PRIORITY_LEVELS = [
  {
    priority: 'HIGH',
    color: 'bg-chart-1',
    label: () => m.wishlist_priority_high(),
    longLabel: () => m.wishlist_item_card_high_priority()
  },
  {
    priority: 'NORMAL',
    color: 'bg-chart-2',
    label: () => m.wishlist_priority_normal(),
    longLabel: () => m.wishlist_item_card_normal_priority()
  },
  {
    priority: 'LOW',
    color: 'bg-chart-3',
    label: () => m.wishlist_priority_low(),
    longLabel: () => m.wishlist_item_card_low_priority()
  }
] as const satisfies {
  priority: WishlistPriority;
  color: string;
  label: () => string;
  longLabel: () => string;
}[];

/** The part of an item's menu that shows its priority and changes it */
export function priorityChoice(
  value: WishlistPriority,
  onChange: (priority: WishlistPriority) => void
): MenuChoice {
  return {
    label: m.wishlist_field_priority(),
    value,
    options: PRIORITY_LEVELS.map(({ priority, label }) => ({ value: priority, label: label() })),
    onSelect: (selected) => {
      const level = PRIORITY_LEVELS.find(({ priority }) => priority === selected);
      if (level) onChange(level.priority);
    }
  };
}

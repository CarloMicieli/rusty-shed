import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

import PreordersCard from '#lib/features/dashboard/components/PreordersCard.svelte';

describe('PreordersCard', () => {
  it('shows how many there are, and when the next one is expected', () => {
    render(PreordersCard, { count: 2, nextDate: '2027-06-30' });
    const card = screen.getByRole('region', { name: 'Preorders' });
    expect(card).toHaveTextContent('2');
    expect(card).toHaveTextContent('Next expected on Jun 30, 2027');
  });

  it('has no date when none is known', () => {
    render(PreordersCard, { count: 1, nextDate: null });
    expect(screen.queryByText(/Next expected/)).not.toBeInTheDocument();
  });
});

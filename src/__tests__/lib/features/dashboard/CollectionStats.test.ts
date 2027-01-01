import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

import CollectionStats from '#lib/features/dashboard/components/CollectionStats.svelte';

const figure = (label: string) => screen.getByText(label).closest('dt')?.nextElementSibling;

describe('CollectionStats', () => {
  it('shows the figure of each category with its note', () => {
    render(CollectionStats, {
      models: 40,
      others: { ownedPublications: 120, wantedPublications: 12, trackPieces: 1340, sceneryKits: 0 }
    });
    expect(figure('Models')).toHaveTextContent('40');
    expect(figure('Publications')).toHaveTextContent('120');
    expect(screen.getByText('12 wanted')).toBeInTheDocument();
    expect(figure('Track')).toHaveTextContent(/^1.?340$/);
    expect(figure('Scenery kits')).toHaveTextContent(/^0$/);
  });

  it('links each tile to its page', () => {
    render(CollectionStats, { models: 2, others: null });
    const links = screen.getAllByRole('link');
    expect(links.map((link) => [link.textContent?.trim(), link.getAttribute('href')])).toEqual([
      ['Models', '/collection'],
      ['Publications', '/publications'],
      ['Track', '/accessories/tracks'],
      ['Scenery kits', '/accessories/scenery']
    ]);
  });

  it('has a dash for what is not loaded', () => {
    render(CollectionStats, { models: 2, others: null });
    expect(figure('Models')).toHaveTextContent('2');
    expect(figure('Track')).toHaveTextContent('—');
    expect(screen.queryByText('0 wanted')).not.toBeInTheDocument();
  });
});

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({ getFormationUsages: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import FormationUseWarning from '#lib/components/FormationUseWarning.svelte';

const usage = (vehicle: string, formation: string) => ({
  owned_rolling_stock_id: vehicle,
  formation_id: formation,
  formation_name: formation
});

describe('FormationUseWarning', () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('names once each formation that uses one of the vehicles', async () => {
    commands.getFormationUsages.mockResolvedValue([
      usage('a', 'Rapido'),
      usage('b', 'Rapido'),
      usage('b', 'TEE'),
      usage('c', 'Local')
    ]);
    render(FormationUseWarning, { vehicleIds: ['a', 'b'] });
    expect(await screen.findByText(/^In use in formations: Rapido, TEE\./)).toBeInTheDocument();
  });

  it('says nothing about vehicles in no formation', async () => {
    commands.getFormationUsages.mockResolvedValue([usage('c', 'Local')]);
    render(FormationUseWarning, { vehicleIds: ['a'] });
    await waitFor(() => expect(commands.getFormationUsages).toHaveBeenCalled());
    expect(screen.getByRole('status')).toBeEmptyDOMElement();
  });

  it('says when it could not check', async () => {
    commands.getFormationUsages.mockRejectedValue(new Error('Database unavailable'));
    render(FormationUseWarning, { vehicleIds: ['a'] });
    expect(await screen.findByText(/Couldn't check which formations/)).toBeInTheDocument();
  });
});

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

const commands = vi.hoisted(() => ({ createRailwayTrackProduct: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import type { TrackProductView } from '#lib/bindings.ts';
import TrackProductDrawer from '#lib/features/track-inventory/components/TrackProductDrawer.svelte';

const product: TrackProductView = {
  track_id: 'trn:track:1',
  manufacturer_id: 'trn:manufacturer:tillig',
  product_code: '83101',
  description: 'Straight 166 mm',
  track_type: 'STRAIGHT',
  track_code: 'CODE_83',
  with_roadbed: false,
  length: null,
  radius: null
} as TrackProductView;

const question = () => screen.queryByRole('alertdialog');
const user = userEvent.setup({ pointerEventsCheck: 0 });

describe('TrackProductDrawer', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
  });

  it('asks before the text that was typed is lost', async () => {
    const onClose = vi.fn();
    render(TrackProductDrawer, { open: true, manufacturers: [], onClose });
    await user.type(screen.getByLabelText('Product Code *'), '83101');

    await user.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(question()).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Keep editing' }));
    expect(screen.getByLabelText('Product Code *')).toHaveValue('83101');
    expect(onClose).not.toHaveBeenCalled();

    await user.keyboard('{Escape}');
    await user.click(screen.getByRole('button', { name: 'Discard' }));
    expect(onClose).toHaveBeenCalledOnce();
  });

  it('closes an unchanged product at once', async () => {
    const onClose = vi.fn();
    const edit = { product, onUpdate: vi.fn() };
    render(TrackProductDrawer, { open: true, manufacturers: [], onClose, edit });
    await user.keyboard('{Escape}');
    expect(question()).not.toBeInTheDocument();
    expect(onClose).toHaveBeenCalledOnce();
  });

  it('sets the scale and clears the power method', async () => {
    const onUpdate = vi.fn().mockResolvedValue({ ok: true, data: null });
    const edit = { product: { ...product, power_method: 'DC' as const }, onUpdate };
    render(TrackProductDrawer, { open: true, manufacturers: [], edit });

    await user.click(screen.getByLabelText('Scale'));
    await user.click(await screen.findByRole('button', { name: 'TT (1:120)' }));
    await user.click(screen.getByLabelText('Power method'));
    await user.click(await screen.findByRole('button', { name: 'Not specified' }));
    await user.click(screen.getByRole('button', { name: 'Save' }));

    expect(onUpdate).toHaveBeenCalledWith(
      expect.objectContaining({ scale: 'TT', powerMethod: null })
    );
  });

  it('shows the details in another language without editing them', async () => {
    const onUpdate = vi.fn().mockResolvedValue({ ok: true, data: null });
    const german = { ...product, details: 'Mit Bettung', details_language: 'de' as const };
    render(TrackProductDrawer, {
      open: true,
      manufacturers: [],
      edit: { product: german, onUpdate }
    });
    const details = screen.getByLabelText('Details');
    expect(details).toHaveValue('');
    expect(details).toHaveAttribute('placeholder', 'Mit Bettung');
    expect(details).toHaveAccessibleDescription(/German/);

    await user.type(details, 'With roadbed');
    await user.click(screen.getByRole('button', { name: 'Save' }));
    expect(onUpdate).toHaveBeenCalledWith(
      expect.objectContaining({ lang: 'en', details: 'With roadbed' })
    );
  });

  it('shows why a product was not saved', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    const onSaved = vi.fn();
    const onUpdate = vi.fn().mockResolvedValue({
      ok: false,
      error: { kind: 'database', message: 'Database write failed', retryable: true }
    });
    render(TrackProductDrawer, {
      open: true,
      manufacturers: [],
      edit: { product, onUpdate },
      onSaved
    });
    await user.click(screen.getByRole('button', { name: 'Save' }));
    expect(await screen.findByRole('alert')).toBeInTheDocument();
    expect(onSaved).not.toHaveBeenCalled();
  });
});

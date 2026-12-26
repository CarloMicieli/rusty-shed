import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mockCommands, mockToaster } = vi.hoisted(() => ({
  mockCommands: {
    getManufacturers: vi.fn(),
    getSellers: vi.fn(),
    mergeManufacturers: vi.fn(),
    mergeSellers: vi.fn()
  },
  mockToaster: { success: vi.fn(), signal: vi.fn() }
}));

vi.mock('#lib/bindings.ts', () => ({ commands: mockCommands }));
vi.mock('#lib/toaster.ts', () => ({ toaster: mockToaster }));

import LibrarySection from '#lib/features/settings/components/library/LibrarySection.svelte';
import MergeEntityDialog from '#lib/features/settings/components/library/MergeEntityDialog.svelte';
import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';

describe('MergeEntities', () => {
  it('requires selecting a target before merge confirm is enabled', () => {
    render(MergeEntityDialog, {
      props: {
        open: true,
        sourceName: 'Source Seller',
        sourceId: 'source',
        options: [
          {
            id: 'source',
            name: 'Source Seller',
            countryCode: null,
            usageCount: 0,
            isSystemSeeded: false
          },
          {
            id: 'target',
            name: 'Target Seller',
            countryCode: null,
            usageCount: 0,
            isSystemSeeded: false
          }
        ],
        targetId: null,
        onTargetChange: vi.fn(),
        onOpenChange: vi.fn(),
        onConfirm: vi.fn()
      }
    });

    expect(screen.getByText('Choose a target entity to continue.')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Merge' })).toBeDisabled();
  });

  it('does not render source as merge target option', () => {
    render(MergeEntityDialog, {
      props: {
        open: true,
        sourceName: 'Source Seller',
        sourceId: 'source',
        options: [
          {
            id: 'source',
            name: 'Source Seller',
            countryCode: null,
            usageCount: 0,
            isSystemSeeded: false
          },
          {
            id: 'target',
            name: 'Target Seller',
            countryCode: null,
            usageCount: 0,
            isSystemSeeded: false
          }
        ],
        targetId: null,
        onTargetChange: vi.fn(),
        onOpenChange: vi.fn(),
        onConfirm: vi.fn()
      }
    });

    const optionLabels = Array.from(screen.getAllByRole('option')).map((el) => el.textContent);
    expect(optionLabels).toContain('Target Seller');
    expect(optionLabels).not.toContain('Source Seller');
  });

  it('calls onTargetChange when target is selected', async () => {
    const onTargetChange = vi.fn();

    render(MergeEntityDialog, {
      props: {
        open: true,
        sourceName: 'Source Seller',
        sourceId: 'source',
        options: [
          {
            id: 'target',
            name: 'Target Seller',
            countryCode: null,
            usageCount: 0,
            isSystemSeeded: false
          }
        ],
        targetId: null,
        onTargetChange,
        onOpenChange: vi.fn(),
        onConfirm: vi.fn()
      }
    });

    await fireEvent.change(screen.getByLabelText('Target entity'), {
      target: { value: 'target' }
    });

    expect(onTargetChange).toHaveBeenCalledWith('target');
  });
});

describe.each([
  { tab: 'manufacturers', merge: mockCommands.mergeManufacturers },
  { tab: 'sellers', merge: mockCommands.mergeSellers }
] as const)('Merging $tab in the library', ({ tab, merge }) => {
  const source = { id: 'source', name: 'Source', usageCount: 1, isSystemSeeded: false };
  const target = { id: 'target', name: 'Target', usageCount: 0, isSystemSeeded: false };

  beforeEach(() => {
    vi.resetAllMocks();
    settingsState.setLibrarySearchQuery('');
    settingsState.setLibraryRows({ manufacturers: [], sellers: [], buyers: [] });
    settingsState.setLibraryTab(tab);
    mockCommands.getManufacturers.mockResolvedValue([source, target]);
    mockCommands.getSellers.mockResolvedValue([source, target]);
  });

  async function startMerge() {
    const pending = Promise.withResolvers<{ relinkedCount: number }>();
    merge.mockReturnValue(pending.promise);
    render(LibrarySection);

    const [open] = await screen.findAllByRole('button', { name: 'Merge Source' });
    await fireEvent.click(open);
    await fireEvent.change(await screen.findByLabelText('Target entity'), {
      target: { value: 'target' }
    });
    await fireEvent.click(screen.getByRole('button', { name: 'Merge' }));
    expect(merge).toHaveBeenCalledWith({ sourceId: 'source', targetId: 'target' });
    return pending;
  }

  it('closes the dialog after a successful merge', async () => {
    const pending = await startMerge();
    mockCommands.getManufacturers.mockResolvedValue([target]);
    mockCommands.getSellers.mockResolvedValue([target]);
    pending.resolve({ relinkedCount: 1 });

    await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());
    expect(mockToaster.success).toHaveBeenCalledOnce();
    expect(mockToaster.signal).not.toHaveBeenCalled();
  });

  it('stays open during the merge and after a failure, then can be closed', async () => {
    const pending = await startMerge();

    expect(screen.getByRole('button', { name: 'Cancel' })).toBeDisabled();
    await fireEvent.keyDown(document, { key: 'Escape' });
    // Leave time for a closing dialog to be removed
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(screen.getByRole('alertdialog')).toBeInTheDocument();

    pending.reject({ DatabaseError: { message: 'disk full' } });
    await waitFor(() => expect(mockToaster.signal).toHaveBeenCalledOnce());
    expect(screen.getByRole('alertdialog')).toBeInTheDocument();
    expect(mockToaster.success).not.toHaveBeenCalled();
    await waitFor(() => expect(screen.getByRole('button', { name: 'Merge' })).toBeEnabled());

    await fireEvent.keyDown(document, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());
  });
});

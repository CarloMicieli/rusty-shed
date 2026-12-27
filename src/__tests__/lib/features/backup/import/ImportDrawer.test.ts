import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const importer = vi.hoisted(() => ({
  isImporting: false,
  cancel: vi.fn().mockResolvedValue(undefined)
}));
vi.mock('#lib/features/backup/import/ImportState.svelte.ts', () => ({
  ImportState: class {
    constructor() {
      return importer;
    }
  }
}));
vi.mock('#lib/features/backup/import/components/ImportWizard.svelte', () => ({
  default: function ImportWizardStub() {}
}));

import ImportDrawer from '#lib/features/backup/import/components/ImportDrawer.svelte';

describe('ImportDrawer', () => {
  beforeEach(() => vi.clearAllMocks());

  it.each([
    { isImporting: false, closed: 1 },
    { isImporting: true, closed: 0 }
  ])('with isImporting $isImporting, closes $closed times', async ({ isImporting, closed }) => {
    importer.isImporting = isImporting;
    const onClose = vi.fn();
    render(ImportDrawer, { open: true, onClose });
    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());
    await fireEvent.click(screen.getAllByRole('button', { name: /close/i })[0]);
    expect(onClose).toHaveBeenCalledTimes(closed);
    expect(importer.cancel).toHaveBeenCalledTimes(closed);
  });
});

import { cleanup, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { RecordCounts } from '#lib/bindings.ts';

const invoke = vi.hoisted(() => vi.fn());
const open = vi.hoisted(() => vi.fn());

vi.mock('#lib/features/collecting/CollectionState.svelte.ts', async (importOriginal) =>
  (await import('../../../../mocks/collection-context')).withCollectionContext(importOriginal)
);
const fetchWishlists = vi.hoisted(() => vi.fn());
vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  getWishlistContext: () => ({ fetchWishlists })
}));
vi.mock('@tauri-apps/api/core', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  invoke
}));
vi.mock('@tauri-apps/api/path', () => ({ homeDir: vi.fn().mockResolvedValue('/home/user') }));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open }));
vi.mock('@tauri-apps/api/webviewWindow', () => ({
  getCurrentWebviewWindow: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) })
}));

import ImportWizard from '#lib/features/backup/import/components/ImportWizard.svelte';
import { ImportState } from '#lib/features/backup/import/ImportState.svelte.ts';

const counts = (railwayModels = 0) => ({ railwayModels }) as RecordCounts;

const preview = {
  sessionId: 's1',
  totalRecords: counts(2),
  currentRecords: counts(),
  newRecords: counts(2),
  duplicateRecords: counts(),
  duplicateDetails: {},
  errors: [],
  warnings: [],
  canImport: true
};
const result = {
  sessionId: 's1',
  status: 'success',
  added: counts(2),
  skipped: counts(),
  imagesImported: 0,
  imagesFailed: [],
  durationMs: 1200,
  warnings: [],
  issues: [],
  safetyCopy: null
};

let answers: Record<string, () => unknown>;
const commandsSent = () => invoke.mock.calls.map(([command]) => command as string);

function renderWizard() {
  const onFinish = vi.fn();
  const { unmount } = render(ImportWizard, { importer: new ImportState(), onFinish });
  return { onFinish, unmount, user: userEvent.setup() };
}

async function chooseArchive(user: ReturnType<typeof userEvent.setup>) {
  await user.click(screen.getByRole('button', { name: 'Select File' }));
}

describe('ImportWizard', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    open.mockResolvedValue('/home/user/backup.zip');
    answers = {
      analyze_import_package: () => ({
        sessionId: 's1',
        recordCounts: counts(2),
        validationStatus: 'valid'
      }),
      get_import_preview: () => preview,
      execute_import: () => result,
      cancel_import_session: () => null,
      get_collection: () => ({ items: [] })
    };
    invoke.mockImplementation(async (command: string) => {
      const answer = answers[command];
      if (!answer) throw new Error(`Unexpected command: ${command}`);
      return answer();
    });
  });

  it('imports nothing until the preview is confirmed, then reloads the collection and the wishlists', async () => {
    const { onFinish, user } = renderWizard();
    await chooseArchive(user);

    const confirm = await screen.findByRole('button', { name: 'Confirm Import' });
    expect(commandsSent()).toEqual(['analyze_import_package', 'get_import_preview']);

    await user.click(confirm);
    expect(await screen.findByText('Import Complete')).toBeInTheDocument();
    await waitFor(() => expect(commandsSent()).toContain('get_collection'));
    expect(fetchWishlists).toHaveBeenCalledOnce();
    expect(onFinish).not.toHaveBeenCalled();

    await user.click(screen.getByRole('button', { name: 'Close' }));
    expect(onFinish).toHaveBeenCalledExactlyOnceWith(true);
    // Ready for another archive
    expect(screen.getByRole('button', { name: 'Select File' })).toBeInTheDocument();
  });

  it('imports in the way that is chosen when there is data', async () => {
    answers.get_import_preview = () => ({ ...preview, currentRecords: counts(7) });
    const { user } = renderWizard();
    await chooseArchive(user);
    await user.click(await screen.findByRole('radio', { name: /^Replace/ }));
    await user.click(screen.getByRole('button', { name: 'Replace my data' }));
    const dialog = within(await screen.findByRole('alertdialog'));
    expect(commandsSent()).not.toContain('execute_import');

    await user.type(dialog.getByRole('textbox'), 'REPLACE');
    await user.click(dialog.getByRole('button', { name: 'Replace my data' }));
    expect(await screen.findByText('Import Complete')).toBeInTheDocument();
    expect(invoke.mock.calls.find(([command]) => command === 'execute_import')?.[1]).toEqual({
      args: { sessionId: 's1', mode: 'replace' }
    });
  });

  it('ends the session on the backend when the preview is cancelled', async () => {
    const { onFinish, user } = renderWizard();
    await chooseArchive(user);
    await user.click(await screen.findByRole('button', { name: 'Cancel' }));

    await waitFor(() => expect(onFinish).toHaveBeenCalledExactlyOnceWith(false));
    expect(commandsSent()).toContain('cancel_import_session');
    expect(commandsSent()).not.toContain('execute_import');
  });

  it('ends the session when it is closed in another way', async () => {
    const { unmount, user } = renderWizard();
    await chooseArchive(user);
    await screen.findByRole('button', { name: 'Confirm Import' });
    unmount();
    await waitFor(() => expect(commandsSent()).toContain('cancel_import_session'));
  });

  it('goes back to the first step, with the reason, when the archive cannot be read', async () => {
    answers.analyze_import_package = () => {
      throw { NotFound: { message: 'manifest.json is missing', error_id: 'e1' } };
    };
    const { user } = renderWizard();
    await chooseArchive(user);

    expect(await screen.findByText(/manifest\.json not found in archive/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Select File' })).toBeInTheDocument();
    expect(commandsSent()).not.toContain('get_import_preview');
  });

  it('does not report an import that failed as done', async () => {
    answers.execute_import = () => {
      throw { DatabaseError: { message: 'disk full', error_id: 'e1' } };
    };
    const { onFinish, user } = renderWizard();
    await chooseArchive(user);
    await user.click(await screen.findByRole('button', { name: 'Confirm Import' }));

    expect(await screen.findByText(/Import failed\. Please try again\./)).toBeInTheDocument();
    expect(screen.queryByText('Import Complete')).not.toBeInTheDocument();
    expect(commandsSent()).not.toContain('get_collection');
    expect(onFinish).not.toHaveBeenCalled();
  });

  it('tells whoever opened it that nothing was imported when the report says it failed', async () => {
    answers.execute_import = () => ({ ...result, status: 'failed', added: counts() });
    const { onFinish, user } = renderWizard();
    await chooseArchive(user);
    await user.click(await screen.findByRole('button', { name: 'Confirm Import' }));
    expect(await screen.findByText('Import Failed')).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Close' }));
    expect(onFinish).toHaveBeenCalledExactlyOnceWith(false);
  });
});

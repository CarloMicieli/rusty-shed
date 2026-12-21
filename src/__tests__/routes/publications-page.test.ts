import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getPublications: vi.fn(),
  getMagazineSeries: vi.fn(),
  createPublication: vi.fn(),
  updatePublication: vi.fn(),
  deletePublication: vi.fn(),
  setPublicationOwnership: vi.fn(),
  renameMagazineSeries: vi.fn(),
  getProductImage: vi.fn(),
  uploadProductImageBytes: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('$lib/bindings', () => ({ commands }));
vi.mock('$lib/toaster', () => ({ toaster }));
vi.mock('@tauri-apps/plugin-fs', () => ({
  readFile: vi.fn(() => Promise.resolve(new Uint8Array([1])))
}));
vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn(() => Promise.resolve('/a/front.png'))
}));
vi.mock('@tauri-apps/api/path', () => ({ homeDir: vi.fn(() => Promise.resolve('/home')) }));
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(() => Promise.resolve(null)),
  convertFileSrc: (path: string) => path
}));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(() => Promise.resolve(() => {})) }));

vi.mock('cropperjs', () => {
  const selection = {
    $center: () => {},
    $change: () => {},
    $toCanvas: () =>
      Promise.resolve({ toBlob: (done: BlobCallback) => done(new Blob([new Uint8Array([7])])) })
  };
  const image = { $ready: () => Promise.resolve(), $center: () => {} };
  return {
    default: class {
      getCropperCanvas = () => document.createElement('div');
      getCropperSelection = () => selection;
      getCropperImage = () => image;
      destroy = () => {};
    }
  };
});

import { PublicationsState } from '$lib/features/publications';
import { makeBook, makeIssue, owned, wanted } from '../lib/features/publications/fixtures';
import Harness from './PublicationsPageHarness.svelte';

const STEAM = 'trn:publication:steam';
const ISSUE_100 = 'trn:publication:itreni-issue-100';
const views = [
  makeBook('Steam', owned('2025-03-01', 'Gift')),
  makeBook('Alpine Lines'),
  makeIssue('iTreni', '100', { kind: 'month', year: 2025, month: 1 }, wanted),
  makeIssue('iTreni', '102', { kind: 'month', year: 2025, month: 3 }, owned())
];

let publications: PublicationsState;

async function renderPage() {
  const result = render(Harness, { publications });
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());
  return result;
}

const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));
const type = (element: HTMLElement, value: string) =>
  fireEvent.input(element, { target: { value } });
const titles = () =>
  screen.getAllByRole('rowheader').map((row) => within(row).getByRole('button').textContent.trim());

async function openDetails(title: string) {
  await click(title);
  return within(await screen.findByRole('dialog', { name: title }));
}

describe('routes/publications/+page.svelte', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    publications = new PublicationsState();
    commands.getPublications.mockResolvedValue(views);
    commands.getMagazineSeries.mockResolvedValue([
      {
        id: 'trn:magazine-series:itreni',
        name: 'iTreni',
        missing: [{ from: 101, to: 101, year: null }]
      }
    ]);
    commands.createPublication.mockResolvedValue('trn:publication:new');
    commands.getProductImage.mockResolvedValue(null);
    commands.uploadProductImageBytes.mockResolvedValue(null);
    for (const command of [
      'updatePublication',
      'deletePublication',
      'setPublicationOwnership',
      'renameMagazineSeries'
    ] as const) {
      commands[command].mockResolvedValue(null);
    }
  });

  it('invites to add the first publication', async () => {
    commands.getPublications.mockResolvedValue([]);
    await renderPage();
    expect(screen.getByText('No publications yet')).toBeInTheDocument();
  });

  it('shows a failure and tries again', async () => {
    commands.getPublications.mockRejectedValueOnce(new Error('Database unavailable'));
    await renderPage();
    expect(await screen.findByRole('alert')).toHaveTextContent('Database unavailable');
    await click('Retry');
    await waitFor(() => expect(titles()).toHaveLength(4));
  });

  it('filters, and keeps the filters when the page is left and opened again', async () => {
    const { unmount } = await renderPage();
    expect(titles()).toEqual(['Alpine Lines', 'iTreni no. 100', 'iTreni no. 102', 'Steam']);

    await click('Magazines');
    await click('Owned');
    await type(screen.getByRole('searchbox'), 'itreni');
    expect(titles()).toEqual(['iTreni no. 102']);

    unmount();
    await renderPage();
    expect(titles()).toEqual(['iTreni no. 102']);
    expect(screen.getByRole('searchbox')).toHaveValue('itreni');
    expect(screen.getByRole('button', { name: 'Magazines' })).toHaveAttribute(
      'aria-pressed',
      'true'
    );

    await type(screen.getByRole('searchbox'), 'nothing');
    await click('Clear all filters');
    expect(titles()).toHaveLength(4);
  });

  it('adds a book to the collection', async () => {
    await renderPage();
    await click('Add publication');
    const form = within(await screen.findByRole('dialog', { name: 'Add publication' }));

    await fireEvent.click(form.getByRole('button', { name: 'Save' }));
    expect(await form.findByText('Title is required')).toBeInTheDocument();
    expect(form.getByText('Enter at least one author')).toBeInTheDocument();
    expect(commands.createPublication).not.toHaveBeenCalled();

    await type(form.getByLabelText('Title *'), 'Diesel');
    await type(form.getByLabelText('Author 1'), 'First');
    await fireEvent.click(form.getByRole('button', { name: 'Add author' }));
    await type(await form.findByLabelText('Author 2'), 'Second');
    await type(form.getByLabelText('Publisher *'), 'Ian Allan');
    await type(form.getByLabelText('ISBN'), '0-306-40615-2');
    await fireEvent.click(form.getByRole('button', { name: 'Save' }));

    await waitFor(() =>
      expect(commands.createPublication).toHaveBeenCalledExactlyOnceWith({
        publication: {
          language: 'en',
          pages: null,
          details: {
            type: 'BOOK',
            title: 'Diesel',
            authors: ['First', 'Second'],
            publisher: 'Ian Allan',
            isbn: '0-306-40615-2',
            edition: null
          }
        },
        ownership: { status: 'OWNED', acquiredAt: null, notes: null }
      })
    );
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  });

  describe('cover of a new publication', () => {
    async function fillFormWithCover() {
      await renderPage();
      await click('Add publication');
      const form = within(await screen.findByRole('dialog', { name: 'Add publication' }));
      await type(form.getByLabelText('Title *'), 'Diesel');
      await type(form.getByLabelText('Author 1'), 'First');
      await type(form.getByLabelText('Publisher *'), 'Ian Allan');
      await fireEvent.click(form.getByRole('button', { name: 'Upload Image' }));
      const crop = within(await screen.findByRole('dialog', { name: 'Crop Image' }));
      const confirm = crop.getByRole('button', { name: 'Apply Crop' });
      await waitFor(() => expect(confirm).toBeEnabled());
      await fireEvent.click(confirm);
      await form.findByRole('button', { name: 'Change Image' });
      return form;
    }

    it('is stored once the publication is saved', async () => {
      const form = await fillFormWithCover();
      expect(commands.uploadProductImageBytes).not.toHaveBeenCalled();
      await fireEvent.click(form.getByRole('button', { name: 'Save' }));
      await waitFor(() =>
        expect(commands.uploadProductImageBytes).toHaveBeenCalledExactlyOnceWith({
          owner: { type: 'publication', id: 'trn:publication:new' },
          fileName: 'front.jpg',
          fileData: [7]
        })
      );
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(toaster.error).not.toHaveBeenCalled();
    });

    it('can be removed again without asking', async () => {
      const form = await fillFormWithCover();
      await fireEvent.click(form.getByRole('button', { name: 'Delete Image' }));
      await form.findByRole('button', { name: 'Upload Image' });
      await fireEvent.click(form.getByRole('button', { name: 'Save' }));
      await waitFor(() => expect(commands.createPublication).toHaveBeenCalledOnce());
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.uploadProductImageBytes).not.toHaveBeenCalled();
    });

    it('does not lose the publication when only the cover fails', async () => {
      commands.uploadProductImageBytes.mockRejectedValue(new Error('Disk full'));
      const form = await fillFormWithCover();
      await fireEvent.click(form.getByRole('button', { name: 'Save' }));
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.createPublication).toHaveBeenCalledOnce();
      expect(toaster.error).toHaveBeenCalledWith({
        title: expect.stringContaining('was saved, but not its cover')
      });
    });
  });

  it('keeps the form open when the ISBN is taken', async () => {
    commands.updatePublication.mockRejectedValue({ Conflict: 'ISBN' });
    await renderPage();
    const details = await openDetails('Steam');
    await fireEvent.click(details.getByRole('button', { name: 'Edit publication' }));
    const form = within(await screen.findByRole('dialog', { name: 'Edit publication' }));
    expect(form.getByLabelText('Title *')).toHaveValue('Steam');
    // The type cannot change any more
    expect(form.queryByRole('button', { name: 'Magazine issue' })).not.toBeInTheDocument();
    await type(form.getByLabelText('Title *'), 'Steam Again');
    await fireEvent.click(form.getByRole('button', { name: 'Save' }));
    expect(await form.findByText('There is already a book with this ISBN')).toBeInTheDocument();
    expect(commands.updatePublication).toHaveBeenCalledWith(
      STEAM,
      expect.objectContaining({ details: expect.objectContaining({ title: 'Steam Again' }) })
    );
  });

  it('groups by magazine and adds a missing issue to the want list', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('checkbox', { name: 'Group by magazine' }));
    expect(screen.getByRole('heading', { name: 'iTreni 2' })).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Books 2' })).toBeInTheDocument();

    await click('Add missing issue 101');
    const form = within(await screen.findByRole('dialog', { name: 'Add publication' }));
    await waitFor(() => expect(form.getByLabelText('Issue number *')).toHaveValue('101'));
    expect(form.getByLabelText('Magazine *')).toHaveTextContent('iTreni');
    expect(form.getByLabelText('Language *')).toHaveTextContent('Italian');
    await type(form.getByLabelText('Year *'), '2025');
    await fireEvent.click(form.getByLabelText('Month *'));
    const option = await screen.findByRole('option', { name: 'February' });
    await fireEvent.pointerUp(option);
    await fireEvent.click(form.getByRole('button', { name: 'Save' }));

    await waitFor(() =>
      expect(commands.createPublication).toHaveBeenCalledExactlyOnceWith({
        publication: {
          language: 'it',
          pages: null,
          details: {
            type: 'MAGAZINE',
            seriesName: 'iTreni',
            number: '101',
            period: { kind: 'month', year: 2025, month: 2 }
          }
        },
        ownership: wanted
      })
    );
  });

  it('marks a wanted issue as owned', async () => {
    await renderPage();
    const details = await openDetails('iTreni no. 100');
    await fireEvent.click(details.getByRole('button', { name: 'Mark as owned' }));
    const dialog = within(await screen.findByRole('dialog', { name: 'Mark as owned' }));
    await type(dialog.getByLabelText('Notes'), 'From the fair');
    await fireEvent.click(dialog.getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(commands.setPublicationOwnership).toHaveBeenCalledExactlyOnceWith({
        id: ISSUE_100,
        ownership: { status: 'OWNED', acquiredAt: null, notes: 'From the fair' }
      })
    );
  });

  it('adds to the want list and takes off it without asking', async () => {
    await renderPage();
    const alpine = await openDetails('Alpine Lines');
    await fireEvent.click(alpine.getByRole('button', { name: 'Add to want list' }));
    expect(commands.setPublicationOwnership).toHaveBeenLastCalledWith({
      id: 'trn:publication:alpine-lines',
      ownership: wanted
    });
    await fireEvent.click(alpine.getAllByRole('button', { name: 'Close' })[0]);

    const issue = await openDetails('iTreni no. 100');
    await fireEvent.click(issue.getByRole('button', { name: 'Remove from want list' }));
    expect(commands.setPublicationOwnership).toHaveBeenLastCalledWith({
      id: ISSUE_100,
      ownership: null
    });
  });

  it('asks before losing the date and notes, or the publication', async () => {
    await renderPage();
    const details = await openDetails('Steam');
    await fireEvent.click(details.getByRole('button', { name: 'Remove from collection' }));
    let question = within(await screen.findByRole('alertdialog'));
    expect(commands.setPublicationOwnership).not.toHaveBeenCalled();
    await fireEvent.click(question.getByRole('button', { name: 'Remove from collection' }));
    await waitFor(() =>
      expect(commands.setPublicationOwnership).toHaveBeenCalledWith({ id: STEAM, ownership: null })
    );

    await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());
    await fireEvent.click(details.getByRole('button', { name: 'Delete publication' }));
    question = within(await screen.findByRole('alertdialog'));
    commands.getPublications.mockResolvedValue(views.slice(1));
    await fireEvent.click(question.getByRole('button', { name: 'Delete' }));
    await waitFor(() => expect(commands.deletePublication).toHaveBeenCalledWith(STEAM));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(titles()).not.toContain('Steam');
  });

  it('renames a magazine and tells when the name is taken', async () => {
    commands.renameMagazineSeries.mockRejectedValueOnce({ Conflict: 'name' });
    publications.bySeries = true;
    await renderPage();
    await click('Rename magazine: iTreni');
    const dialog = within(await screen.findByRole('dialog', { name: 'Rename magazine' }));
    await type(dialog.getByLabelText('New Name'), 'I Treni');
    await fireEvent.click(dialog.getByRole('button', { name: 'Rename' }));
    expect(
      await dialog.findByText('There is already a magazine with this name')
    ).toBeInTheDocument();

    await fireEvent.click(dialog.getByRole('button', { name: 'Rename' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(commands.renameMagazineSeries).toHaveBeenLastCalledWith({
      id: 'trn:magazine-series:itreni',
      newName: 'I Treni'
    });
  });
});

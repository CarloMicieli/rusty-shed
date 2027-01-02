import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getPublications: vi.fn(),
  getMagazineSeries: vi.fn(),
  createPublication: vi.fn(),
  updatePublication: vi.fn(),
  deletePublication: vi.fn(),
  setPublicationOwnership: vi.fn(),
  setPublicationPurchase: vi.fn(),
  getSellers: vi.fn(),
  renameMagazineSeries: vi.fn(),
  getImage: vi.fn(),
  uploadImageBytes: vi.fn(),
  previewImage: vi.fn(),
  encodeAvif: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('@tauri-apps/plugin-fs', () => ({
  // How a JPEG starts
  readFile: vi.fn(() => Promise.resolve(new Uint8Array([0xff, 0xd8, 0xff])))
}));
const openFile = vi.hoisted(() => vi.fn(() => Promise.resolve('/a/front.png')));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: openFile }));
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

import { readFile } from '@tauri-apps/plugin-fs';
import { PublicationsState } from '#lib/features/publications/index.ts';
import * as m from '#lib/paraglide/messages.js';
import { makeBook, makeIssue, owned, wanted } from '../lib/features/publications/fixtures';
import Harness from './PublicationsPageHarness.svelte';

const STEAM = 'trn:publication:steam';
const ISSUE_100 = 'trn:publication:itreni-issue-100';
const views = [
  makeBook('Steam', owned('2025-03-01', 'Gift')),
  makeBook('Alpine Lines'),
  makeIssue('iTreni', '100', { kind: 'month', year: 2025, month: 1 }, wanted, 'ETR'),
  makeIssue('iTreni', '102', { kind: 'month', year: 2025, month: 3 }, owned(), 'ETR')
];

let publications: PublicationsState;

async function renderPage() {
  const result = render(Harness, { publications });
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());
  return result;
}

const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));

/** Picks an option of a filter. The header of a column may have the same name. */
async function choose(filter: string, option: string) {
  const user = userEvent.setup();
  const menu = screen
    .getAllByRole('button', { name: new RegExp(`^${filter}`) })
    .find((button) => !button.closest('table'));
  await user.click(menu!);
  await user.click(await screen.findByRole('checkbox', { name: option }));
  await user.keyboard('{Escape}');
}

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
        publisher: 'ETR',
        missing: [{ from: 101, to: 101, year: null }]
      }
    ]);
    commands.createPublication.mockResolvedValue('trn:publication:new');
    commands.getSellers.mockResolvedValue([{ id: 'trn:seller:shop', name: 'Shop' }]);
    commands.getImage.mockResolvedValue(null);
    commands.uploadImageBytes.mockResolvedValue(null);
    for (const command of [
      'updatePublication',
      'deletePublication',
      'setPublicationOwnership',
      'setPublicationPurchase',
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
    expect(await screen.findByRole('alert')).toHaveTextContent('An unexpected error occurred.');
    await click('Retry');
    await waitFor(() => expect(titles()).toHaveLength(4));
  });

  it('filters, and keeps the filters when the page is left and opened again', async () => {
    const { unmount } = await renderPage();
    expect(titles()).toEqual(['Alpine Lines', 'iTreni no. 100', 'iTreni no. 102', 'Steam']);

    await choose('Type', 'Magazines');
    await choose('Status', 'Owned');
    await type(screen.getByRole('searchbox'), 'itreni');
    expect(titles()).toEqual(['iTreni no. 102']);

    unmount();
    await renderPage();
    expect(titles()).toEqual(['iTreni no. 102']);
    expect(screen.getByRole('searchbox')).toHaveValue('itreni');
    expect(screen.getByRole('button', { name: 'Remove Magazines filter' })).toBeInTheDocument();

    await type(screen.getByRole('searchbox'), 'nothing');
    await click('Clear all filters');
    expect(titles()).toHaveLength(4);
  });

  it('takes several values of a filter, and removes them one by one', async () => {
    await renderPage();
    await choose('Status', 'Owned');
    await choose('Status', 'Wanted');
    expect(titles()).toEqual(['iTreni no. 100', 'iTreni no. 102', 'Steam']);

    await click('Remove Owned filter');
    expect(titles()).toEqual(['iTreni no. 100']);
    await choose('Type', 'Books');
    expect(screen.queryAllByRole('rowheader')).toHaveLength(0);
    await click('Clear all filters');
    expect(titles()).toHaveLength(4);
  });

  it('filters books and magazine issues by the year they came out', async () => {
    commands.getPublications.mockResolvedValue([
      ...views,
      makeBook('Diesel', owned(), { publicationYear: 1998 }),
      makeBook('Electric', null, { publicationYear: 2025 }),
      makeIssue('iTreni', '12', { kind: 'year', year: 1998 })
    ]);
    const { unmount } = await renderPage();
    const years = publications.filters.groups.find(({ id }) => id === 'year');
    expect(years?.options.map(({ label }) => label)).toEqual(['2025', '1998']);

    await choose('Year', '1998');
    expect(titles()).toEqual(['Diesel', 'iTreni no. 12']);
    await choose('Status', 'Owned');
    expect(titles()).toEqual(['Diesel']);

    unmount();
    await renderPage();
    expect(titles()).toEqual(['Diesel']);
    await click('Clear all');
    expect(titles()).toHaveLength(7);
  });

  it('sorts by the header of a column, and reverses it', async () => {
    await renderPage();
    const header = () => screen.getByRole('columnheader', { name: 'Period' });
    await click('Period');
    expect(header()).toHaveAttribute('aria-sort', 'ascending');
    expect(titles()).toEqual(['iTreni no. 100', 'iTreni no. 102', 'Alpine Lines', 'Steam']);
    await click('Period');
    expect(header()).toHaveAttribute('aria-sort', 'descending');
    expect(titles()).toEqual(['iTreni no. 102', 'iTreni no. 100', 'Alpine Lines', 'Steam']);

    await type(screen.getByRole('searchbox'), 'itreni');
    expect(titles()).toEqual(['iTreni no. 102', 'iTreni no. 100']);
  });

  it('adds a book to the collection', async () => {
    await renderPage();
    await click('Add publication');
    const form = within(await screen.findByRole('dialog', { name: 'Add publication' }));

    await fireEvent.click(form.getByRole('button', { name: 'Save' }));
    expect(await form.findByText('Title is required')).toBeInTheDocument();
    expect(form.getByText('Enter at least one author')).toBeInTheDocument();
    await waitFor(() => expect(form.getByLabelText('Title *')).toHaveFocus());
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
          coverPrice: null,
          descriptions: { en: null, it: null, de: null, fr: null },
          details: {
            type: 'BOOK',
            title: 'Diesel',
            authors: ['First', 'Second'],
            publisher: 'Ian Allan',
            isbn: '0-306-40615-2',
            edition: null,
            publicationYear: null
          }
        },
        ownership: { status: 'OWNED', acquiredAt: null, notes: null },
        purchase: null
      })
    );
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  });

  it('adds an owned book together with what was paid for it', async () => {
    await renderPage();
    await click('Add publication');
    const form = within(await screen.findByRole('dialog', { name: 'Add publication' }));
    await type(form.getByLabelText('Title *'), 'Diesel');
    await type(form.getByLabelText('Author 1'), 'First');
    await type(form.getByLabelText('Publisher *'), 'Ian Allan');
    await type(form.getByLabelText('Price'), '12.50');
    await fireEvent.blur(form.getByLabelText('Price'));
    await fireEvent.click(form.getByRole('button', { name: 'Save' }));
    expect(await form.findByText('Choose a purchase date')).toBeInTheDocument();
    expect(commands.createPublication).not.toHaveBeenCalled();

    // Only what is owned has been paid
    await fireEvent.click(form.getByRole('button', { name: 'Wanted' }));
    expect(form.queryByLabelText('Price')).not.toBeInTheDocument();
    await fireEvent.click(form.getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(commands.createPublication).toHaveBeenCalledExactlyOnceWith(
        expect.objectContaining({
          ownership: { status: 'WANTED', acquiredAt: null, notes: null },
          purchase: null
        })
      )
    );
  });

  it('edits the cover price, and the description in every language', async () => {
    const steam = makeBook('Steam', null, {
      coverPrice: { amount: 2500, currency: 'GBP' },
      description: { lang: 'it', value: 'Vaporiere' },
      descriptions: { it: 'Vaporiere', de: 'Dampfloks', fr: 'Vapeur' }
    });
    commands.getPublications.mockResolvedValue([steam]);
    await renderPage();
    expect(commands.getPublications).toHaveBeenCalledWith('en');
    const details = await openDetails('Steam');
    expect(details.getByText('£25.00')).toBeInTheDocument();
    expect(details.getByText('Vaporiere')).toHaveAttribute('lang', 'it');
    expect(details.getByTitle('Shown in Italian')).toBeInTheDocument();

    await fireEvent.click(details.getByRole('button', { name: 'Edit publication' }));
    const form = within(await screen.findByRole('dialog', { name: 'Edit publication' }));
    await waitFor(() => expect(form.getByLabelText('Cover price')).toHaveValue('25.00'));
    const descriptions = form.getAllByLabelText(/^Description:/);
    // The language in use comes first
    expect(descriptions.map((field) => (field as HTMLTextAreaElement).value)).toEqual([
      '',
      'Vaporiere',
      'Dampfloks',
      'Vapeur'
    ]);
    await type(form.getByLabelText('Cover price'), '0');
    await fireEvent.blur(form.getByLabelText('Cover price'));
    await fireEvent.click(form.getByRole('button', { name: 'Save' }));
    expect(await form.findByText(m.publications_validation_cover_price())).toBeInTheDocument();

    await type(form.getByLabelText('Cover price'), '30');
    await fireEvent.blur(form.getByLabelText('Cover price'));
    await type(form.getByLabelText('Description: English'), ' Engines ');
    await type(form.getByLabelText('Description: Italian'), 'Locomotive');
    await type(form.getByLabelText('Description: German'), '');
    await fireEvent.click(form.getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(commands.updatePublication).toHaveBeenCalledExactlyOnceWith(
        STEAM,
        expect.objectContaining({
          coverPrice: { amount: 3000, currency: 'GBP' },
          descriptions: { en: 'Engines', it: 'Locomotive', de: null, fr: 'Vapeur' }
        })
      )
    );
  });

  describe('cover of a new publication', () => {
    async function fillFormWithCover(action = 'Apply crop') {
      await renderPage();
      await click('Add publication');
      const form = within(await screen.findByRole('dialog', { name: 'Add publication' }));
      await type(form.getByLabelText('Title *'), 'Diesel');
      await type(form.getByLabelText('Author 1'), 'First');
      await type(form.getByLabelText('Publisher *'), 'Ian Allan');
      await fireEvent.click(form.getByRole('button', { name: 'Upload image' }));
      const crop = within(await screen.findByRole('dialog', { name: 'Crop Image' }));
      const confirm = crop.getByRole('button', { name: action });
      await waitFor(() => expect(confirm).toBeEnabled());
      await fireEvent.click(confirm);
      await form.findByRole('button', { name: 'Change Image' });
      return form;
    }

    it('is stored once the publication is saved', async () => {
      const form = await fillFormWithCover();
      expect(commands.uploadImageBytes).not.toHaveBeenCalled();
      await fireEvent.click(form.getByRole('button', { name: 'Save' }));
      await waitFor(() =>
        expect(commands.uploadImageBytes).toHaveBeenCalledExactlyOnceWith({
          image: { kind: 'publication', id: 'trn:publication:new' },
          fileName: 'front.jpg',
          fileData: [7]
        })
      );
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(toaster.error).not.toHaveBeenCalled();
    });

    it('can be an original AVIF, shown through its preview', async () => {
      const avif = [0, 0, 0, 16, ...'ftypavif'].map((byte) =>
        typeof byte === 'string' ? byte.charCodeAt(0) : byte
      );
      vi.mocked(readFile).mockResolvedValueOnce(new Uint8Array(avif));
      openFile.mockResolvedValueOnce('/a/front.avif');
      commands.previewImage.mockResolvedValue('/previews/1.png');
      const form = await fillFormWithCover('Use original');
      expect(commands.previewImage).toHaveBeenLastCalledWith({ kind: 'bytes', value: avif });
      await waitFor(() =>
        expect(
          form.getAllByRole('img', { name: 'Front cover' })[0].querySelector('img')
        ).toHaveAttribute('src', '/previews/1.png')
      );
      await fireEvent.click(form.getByRole('button', { name: 'Save' }));
      await waitFor(() =>
        expect(commands.uploadImageBytes).toHaveBeenCalledExactlyOnceWith({
          image: { kind: 'publication', id: 'trn:publication:new' },
          fileName: 'front.avif',
          fileData: avif
        })
      );
    });

    it('can be removed again without asking', async () => {
      const form = await fillFormWithCover();
      await fireEvent.click(form.getByRole('button', { name: 'Delete image' }));
      await form.findByRole('button', { name: 'Upload image' });
      await fireEvent.click(form.getByRole('button', { name: 'Save' }));
      await waitFor(() => expect(commands.createPublication).toHaveBeenCalledOnce());
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.uploadImageBytes).not.toHaveBeenCalled();
    });

    it('does not lose the publication when only the cover fails', async () => {
      commands.uploadImageBytes.mockRejectedValue(new Error('Disk full'));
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

  describe('purchase', () => {
    const purchase = {
      price: { amount: 1500, currency: 'EUR' as const },
      sellerId: 'trn:seller:shop',
      sellerName: 'Shop',
      purchaseDate: '2025-03-01'
    };

    it('is only for owned publications', async () => {
      await renderPage();
      const details = await openDetails('Alpine Lines');
      expect(details.queryByRole('button', { name: 'Add purchase details' })).toBeNull();
    });

    it('is added to an owned publication from the day it was acquired', async () => {
      await renderPage();
      const details = await openDetails('Steam');
      await fireEvent.click(details.getByRole('button', { name: 'Add purchase details' }));
      const dialog = within(await screen.findByRole('dialog', { name: 'Add purchase details' }));
      await fireEvent.click(dialog.getByRole('button', { name: 'Save' }));
      expect(await dialog.findByText('Price must be greater than zero')).toBeInTheDocument();

      const price = dialog.getByLabelText('Price *');
      await type(price, '12.50');
      await fireEvent.blur(price);
      await fireEvent.click(dialog.getByRole('button', { name: 'Save' }));
      await waitFor(() =>
        expect(commands.setPublicationPurchase).toHaveBeenCalledExactlyOnceWith({
          id: STEAM,
          purchase: {
            price: { amount: 1250, currency: 'EUR' },
            sellerId: null,
            purchaseDate: '2025-03-01'
          }
        })
      );
    });

    it('is not lost when saving it fails, nor when the sellers are missing', async () => {
      commands.getSellers.mockRejectedValue(new Error('Database unavailable'));
      commands.setPublicationPurchase.mockRejectedValueOnce(new Error('Disk full'));
      commands.getPublications.mockResolvedValue([{ ...views[0], purchase }]);
      await renderPage();
      const details = await openDetails('Steam');
      await fireEvent.click(details.getByRole('button', { name: m.publications_purchase_edit() }));
      const dialog = within(
        await screen.findByRole('dialog', { name: m.publications_purchase_edit() })
      );
      expect(await dialog.findByRole('alert')).toHaveTextContent(m.scenery_error_load_form());
      await fireEvent.click(dialog.getByRole('button', { name: 'Save' }));
      await waitFor(() =>
        expect(dialog.getByRole('alert')).toHaveTextContent(m.scenery_error_save_purchase())
      );
    });

    it('is shown, and removed after a confirmation', async () => {
      commands.getPublications.mockResolvedValue([{ ...views[0], purchase }]);
      await renderPage();
      const details = await openDetails('Steam');
      expect(details.getByText(/Shop · /)).toBeInTheDocument();
      await fireEvent.click(details.getByRole('button', { name: 'Remove purchase' }));
      const dialog = within(await screen.findByRole('alertdialog'));
      await fireEvent.click(dialog.getByRole('button', { name: 'Remove purchase' }));
      await waitFor(() =>
        expect(commands.setPublicationPurchase).toHaveBeenCalledExactlyOnceWith({
          id: STEAM,
          purchase: null
        })
      );
    });

    it('is mentioned before the ownership is removed', async () => {
      commands.getPublications.mockResolvedValue([{ ...makeBook('Steam', owned()), purchase }]);
      await renderPage();
      const details = await openDetails('Steam');
      await fireEvent.click(details.getByRole('button', { name: 'Remove from collection' }));
      expect(await screen.findByRole('alertdialog')).toHaveTextContent('its purchase');
      expect(commands.setPublicationOwnership).not.toHaveBeenCalled();
    });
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
          coverPrice: null,
          descriptions: { en: null, it: null, de: null, fr: null },
          details: {
            type: 'MAGAZINE',
            seriesName: 'iTreni',
            publisher: 'ETR',
            number: '101',
            period: { kind: 'month', year: 2025, month: 2 }
          }
        },
        ownership: wanted,
        purchase: null
      })
    );
  });

  it('lists the publisher instead of the day of acquisition, which stays in the details', async () => {
    await renderPage();
    const header = screen.getByRole('columnheader', { name: 'Publisher' });
    expect(screen.queryByRole('columnheader', { name: 'Acquired on' })).not.toBeInTheDocument();
    const column = screen.getAllByRole('columnheader').indexOf(header);
    const cells = () =>
      screen.getAllByRole('rowheader').map((title) => {
        const row = title.closest('tr')!;
        return row.children[column].textContent.trim();
      });
    expect(cells()).toEqual(['Ian Allan', 'ETR', 'ETR', 'Ian Allan']);
    await click('Publisher');
    expect(cells()).toEqual(['ETR', 'ETR', 'Ian Allan', 'Ian Allan']);

    const steam = await openDetails('Steam');
    expect(steam.getByText(/Acquired on/)).toBeInTheDocument();
    await fireEvent.click(steam.getAllByRole('button', { name: 'Close' })[0]);
    const issue = await openDetails('iTreni no. 100');
    expect(issue.getByText('ETR')).toBeInTheDocument();
  });

  it('shows the publisher of the magazine that is chosen or typed', async () => {
    await renderPage();
    await click('Add publication');
    const form = within(await screen.findByRole('dialog', { name: 'Add publication' }));
    await fireEvent.click(form.getByRole('button', { name: 'Magazine issue' }));
    await fireEvent.click(form.getByRole('button', { name: 'New magazine' }));
    const name = form.getByLabelText('Magazine *');
    const publisher = form.getByLabelText('Publisher');

    await type(name, 'itreni');
    await waitFor(() => expect(publisher).toHaveValue('ETR'));
    await type(name, 'itreni oggi');
    await waitFor(() => expect(publisher).toHaveValue(''));

    // What was written by hand stays
    await type(publisher, 'Duegi');
    await type(name, 'Tutto Treno');
    expect(publisher).toHaveValue('Duegi');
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

  it('keeps the status dialog open when saving fails', async () => {
    commands.setPublicationOwnership.mockRejectedValueOnce(new Error('Disk full'));
    await renderPage();
    const details = await openDetails('iTreni no. 100');
    await fireEvent.click(details.getByRole('button', { name: 'Mark as owned' }));
    const dialog = within(await screen.findByRole('dialog', { name: 'Mark as owned' }));
    await fireEvent.click(dialog.getByRole('button', { name: 'Save' }));
    expect(await dialog.findByRole('alert')).toHaveTextContent(m.publications_error_status());

    await fireEvent.click(dialog.getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(screen.queryByRole('dialog', { name: 'Mark as owned' })).not.toBeInTheDocument()
    );
  });

  it('tells when a publication could not be deleted', async () => {
    commands.deletePublication.mockRejectedValueOnce(new Error('Disk full'));
    await renderPage();
    const details = await openDetails('Steam');
    await fireEvent.click(details.getByRole('button', { name: 'Delete publication' }));
    const question = within(await screen.findByRole('alertdialog'));
    await fireEvent.click(question.getByRole('button', { name: 'Delete' }));
    await waitFor(() =>
      expect(toaster.error).toHaveBeenCalledExactlyOnceWith({
        title: m.publications_error_delete()
      })
    );
    expect(titles()).toContain('Steam');
  });

  it('explains that the purchase of a publication has to go before it', async () => {
    commands.deletePublication.mockRejectedValueOnce({
      Conflict: { reason: { code: 'IN_USE' }, message: 'The publication has a purchase' }
    });
    await renderPage();
    const details = await openDetails('Steam');
    await fireEvent.click(details.getByRole('button', { name: 'Delete publication' }));
    const question = within(await screen.findByRole('alertdialog'));
    await fireEvent.click(question.getByRole('button', { name: 'Delete' }));
    await waitFor(() =>
      expect(toaster.error).toHaveBeenCalledExactlyOnceWith({
        title: m.publications_error_delete_purchased()
      })
    );
    expect(titles()).toContain('Steam');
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

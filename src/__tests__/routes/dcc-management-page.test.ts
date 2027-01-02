import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

const invoke = vi.hoisted(() => vi.fn());
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('#lib/state/global-drawers.svelte.ts', async (importOriginal) =>
  (await import('../mocks/global-drawers')).withGlobalDrawers(importOriginal)
);
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('#lib/state/images.ts', () => ({ loadModelImage: vi.fn().mockResolvedValue(null) }));

import DigitalPage from '../../routes/dcc-management/+page.svelte';
import {
  makeDigital,
  makeInstallable,
  makePurchase,
  makeStock
} from '../lib/features/dcc-management/fixtures';

const decoder = (code: string, decoderInterface = 'NEM_652', decoderType = 'PLAIN') => ({
  id: `trn:decoder:esu:${code}`,
  manufacturerId: 'trn:manufacturer:esu',
  productCode: code,
  decoderType,
  protocol: 'DCC',
  decoderInterface
});

let answers: Record<string, unknown>;

/** Commands that change something, in the order they were sent */
const changes = () =>
  invoke.mock.calls
    .filter(([command]) => !String(command).startsWith('get_'))
    .map((call) => call.slice(0, 2));

function fail(command: string, message: string) {
  const answer = invoke.getMockImplementation();
  invoke.mockImplementation((name: string) =>
    name === command ? Promise.reject(new Error(message)) : answer?.(name)
  );
}

async function renderPage() {
  render(DigitalPage);
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());
}

async function chooseAction(menu: RegExp, action: string) {
  const trigger = screen.getByRole('button', { name: menu });
  await fireEvent.pointerDown(trigger, { button: 0 });
  await fireEvent.click(trigger);
  const item = await screen.findByRole('menuitem', { name: action });
  await fireEvent.pointerUp(item);
  await fireEvent.click(item);
}

async function choose(field: string, option: RegExp) {
  await waitFor(() => expect(screen.getByLabelText(field)).toBeEnabled());
  await fireEvent.click(screen.getByLabelText(field));
  await fireEvent.click(await screen.findByRole('button', { name: option }));
}

/** The command that clears the address and keeps the decoder */
const clearingOf = (id: string, decoderId: string | null) => [
  'update_digital_rolling_stock',
  { args: { id: `trn:owned-rolling-stock:${id}`, decoderId, dccAddress: null } }
];

const typeAddress = (value: string) =>
  fireEvent.input(screen.getByLabelText(/^DCC Address( \*)?$/), { target: { value } });
const save = () => fireEvent.click(screen.getByRole('button', { name: 'Save' }));

describe('routes/dcc-management/+page.svelte', () => {
  it('asks for the vehicles in the language in use', async () => {
    await renderPage();
    const calls = invoke.mock.calls.map((call) => call.slice(0, 2));
    expect(calls).toContainEqual(['get_digital_rolling_stocks', { lang: 'en' }]);
    expect(calls).toContainEqual(['get_installable_rolling_stocks', { lang: 'en' }]);
  });

  beforeEach(() => {
    vi.clearAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    answers = {
      get_digital_summary: { total_non_dummy: 4, digital_count: 2, percentage: 50 },
      get_digital_rolling_stocks: [makeDigital('001', { dcc_address: 44 })],
      get_installable_rolling_stocks: [
        makeInstallable('001', { has_decoder: true }),
        makeInstallable('200', { control: 'DCC_SOUND' }),
        makeInstallable('300'),
        makeInstallable('400', { control: 'NO_DCC' })
      ],
      get_decoders: [
        decoder('58410', 'NEM_652', 'SOUND'),
        decoder('59020'),
        decoder('59029', 'MTC_21'),
        decoder('59110', 'NEM_652', 'FUNCTION')
      ],
      get_manufacturers: [{ id: 'trn:manufacturer:esu', name: 'ESU' }],
      get_sellers: [{ id: 'trn:seller:shop', name: 'Train Shop' }],
      get_decoder_inventory: [makeStock('59020', 2, 1), makeStock('59029', 1, 0, 'MTC_21')],
      get_decoder_purchases: [makePurchase('59020')]
    };
    invoke.mockImplementation((command: string) => Promise.resolve(answers[command] ?? null));
  });

  it('announces that the roster is loading', () => {
    invoke.mockReturnValue(new Promise(() => {}));
    render(DigitalPage);
    expect(screen.getByRole('status', { name: 'Loading the digital roster...' })).toBeVisible();
  });

  it('shows a failed load and tries again', async () => {
    const answer = invoke.getMockImplementation();
    fail('get_digital_summary', 'Database error');
    render(DigitalPage);
    expect(await screen.findByRole('alert')).toHaveTextContent('An unexpected error occurred.');

    invoke.mockImplementation(answer!);
    await fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
    expect(await screen.findByRole('table')).toBeInTheDocument();
  });

  it('groups the vehicles by what is left to set up', async () => {
    await renderPage();
    expect(screen.getAllByRole('rowheader').map((cell) => cell.textContent?.trim())).toEqual([
      expect.stringMatching(/^With an address\s+1$/),
      expect.stringContaining('E.444 001'),
      expect.stringMatching(/^Digital, no address yet\s+1$/),
      expect.stringContaining('E.656 200'),
      expect.stringMatching(/^Ready for a decoder\s+1$/),
      expect.stringContaining('E.656 300')
    ]);
    expect(screen.getByRole('link', { name: 'E.444 001' })).toHaveAttribute(
      'href',
      '/collection/001'
    );
    expect(screen.getByText('2 of 4 vehicles are digital')).toBeInTheDocument();
  });

  it('marks addresses that two vehicles share', async () => {
    answers.get_digital_rolling_stocks = [makeDigital('001'), makeDigital('002')];
    await renderPage();
    expect(screen.getAllByText('Duplicate address')).toHaveLength(2);
  });

  it('searches and clears a search that finds nothing', async () => {
    await renderPage();
    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: '44' } });
    // 44 is an address, but also part of the series E.444
    expect(screen.getAllByRole('link')).toHaveLength(1);

    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: 'nothing' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Clear all filters' }));
    expect(screen.getAllByRole('link')).toHaveLength(3);
  });

  it('filters by prototype, scale, company and epoch, together with the search', async () => {
    answers.get_digital_rolling_stocks = [
      makeDigital('001', { epoch: 'III' }),
      makeDigital('002', { series_code: 'E.656', dcc_address: 4, epoch: 'III' }),
      makeDigital('003', { railway_company_name: 'DB', dcc_address: 5, scale: 'N', epoch: 'V' })
    ];
    answers.get_installable_rolling_stocks = [];
    const user = userEvent.setup();
    await renderPage();
    const choose = async (menu: string, option: string) => {
      await user.click(screen.getByRole('button', { name: new RegExp(`^${menu}`) }));
      await user.click(await screen.findByRole('checkbox', { name: option }));
      await user.keyboard('{Escape}');
    };
    const titles = () => screen.queryAllByRole('link').map((link) => link.textContent?.trim());

    await choose('Epochs', 'III');
    expect(titles()).toEqual(['E.444 001', 'E.656 002']);
    await choose('Prototypes', 'E.656');
    expect(titles()).toEqual(['E.656 002']);
    await choose('Scales', 'N (1:160)');
    expect(screen.getByText('No results found.')).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Remove N (1:160) filter' }));
    await user.click(screen.getByRole('button', { name: 'Remove E.656 filter' }));
    await user.type(screen.getByRole('searchbox'), '001');
    expect(titles()).toEqual(['E.444 001']);

    await user.click(screen.getByRole('button', { name: 'Clear all' }));
    expect(titles()).toHaveLength(3);
    await choose('Companies', 'DB');
    expect(titles()).toEqual(['E.444 003']);
  });

  it('filters by category, of the vehicles on the roster only', async () => {
    answers.get_digital_rolling_stocks = [
      makeDigital('001'),
      makeDigital('002', { category: 'RAILCAR', dcc_address: 4 }),
      makeDigital('003', { category: 'ELECTRIC_MULTIPLE_UNIT', dcc_address: 5 })
    ];
    answers.get_installable_rolling_stocks = [
      makeInstallable('400', { category: 'FREIGHT_CAR', control: 'NO_DCC' })
    ];
    await renderPage();
    const chips = within(screen.getByRole('group', { name: 'Category' }));
    expect(chips.getAllByRole('button').map((chip) => chip.textContent?.trim())).toEqual([
      expect.stringMatching(/^Locomotives\s+1$/),
      expect.stringMatching(/^Railcars & Multiple Units\s+2$/)
    ]);

    await fireEvent.click(chips.getByRole('button', { name: /^Railcars/ }));
    expect(screen.getAllByRole('link')).toHaveLength(2);
    expect(screen.getByText('Vehicles: 2')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /^Remove/ })).not.toBeInTheDocument();

    await fireEvent.click(screen.getByRole('button', { name: 'Clear all' }));
    expect(screen.getAllByRole('link')).toHaveLength(3);
  });

  it('sorts by a column, and reverses it', async () => {
    answers.get_digital_rolling_stocks = [
      makeDigital('001', { dcc_address: 9 }),
      makeDigital('002', { dcc_address: 4 })
    ];
    answers.get_installable_rolling_stocks = [];
    await renderPage();
    const titles = () => screen.getAllByRole('link').map((link) => link.textContent?.trim());
    const header = (name: string) => screen.getByRole('columnheader', { name });
    expect(header('DCC')).toHaveAttribute('aria-sort', 'ascending');
    expect(titles()).toEqual(['E.444 002', 'E.444 001']);

    await fireEvent.click(within(header('Vehicle')).getByRole('button'));
    expect(header('Vehicle')).toHaveAttribute('aria-sort', 'ascending');
    expect(header('DCC')).not.toHaveAttribute('aria-sort');
    expect(titles()).toEqual(['E.444 001', 'E.444 002']);

    await fireEvent.click(within(header('Vehicle')).getByRole('button'));
    expect(header('Vehicle')).toHaveAttribute('aria-sort', 'descending');
    expect(titles()).toEqual(['E.444 002', 'E.444 001']);
  });

  it('offers to install a decoder only when there is a vehicle for it', async () => {
    answers.get_digital_rolling_stocks = [];
    answers.get_installable_rolling_stocks = [makeInstallable('400', { control: 'NO_DCC' })];
    const { unmount } = render(DigitalPage);
    expect(await screen.findByText('No digital vehicles yet')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Install decoder' })).toBeInTheDocument();
    unmount();

    answers.get_installable_rolling_stocks = [];
    await renderPage();
    expect(screen.queryByRole('button', { name: 'Install decoder' })).not.toBeInTheDocument();
  });

  it('installs a decoder in a vehicle chosen in the drawer', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Install decoder' }));
    await choose('Vehicle *', /E.656 400/);
    await choose('Decoder *', /ESU 59020/);
    await typeAddress('77');
    await save();

    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(changes()).toEqual([
      [
        'new_digital_rolling_stock',
        {
          args: {
            ownedRollingStockId: 'trn:owned-rolling-stock:400',
            dccAddress: 77,
            decoderId: 'trn:decoder:esu:59020'
          }
        }
      ]
    ]);
    expect(toaster.success).toHaveBeenCalledOnce();
  });

  it('only offers decoders that fit the socket and drive a vehicle', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Install decoder: E.656 300' }));
    await waitFor(() => expect(screen.getByLabelText(/^Decoder( \*)?$/)).toBeEnabled());
    await fireEvent.click(screen.getByLabelText(/^Decoder( \*)?$/));
    expect(await screen.findByRole('button', { name: /ESU 59020/ })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /ESU 59029/ })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /ESU 59110/ })).not.toBeInTheDocument();
  });

  it('asks for what is missing and checks the range of the address', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Install decoder' }));
    await waitFor(() => expect(screen.getByLabelText(/^Decoder( \*)?$/)).toBeEnabled());
    await typeAddress('10000');
    await save();
    expect(screen.getByText('Please select a rolling stock')).toBeInTheDocument();
    expect(screen.getByText('Please select a decoder')).toBeInTheDocument();
    expect(screen.getByText('Address must be between 1 and 9999')).toBeInTheDocument();
    expect(changes()).toEqual([]);
  });

  it('refuses an address that another vehicle uses', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Set address: E.656 200' }));
    await choose('Decoder', /ESU 59020/);
    await typeAddress('44');
    expect(screen.getByText('Address 44 is already used by E.444 001')).toBeInTheDocument();
    await save();
    expect(changes()).toEqual([]);
  });

  it('saves the address of a vehicle that came with an unknown decoder', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Set address: E.656 200' }));
    expect(screen.getByRole('heading', { name: 'Set address' })).toBeInTheDocument();
    await waitFor(() => expect(screen.getByLabelText(/^Decoder( \*)?$/)).toBeEnabled());
    expect(screen.getByLabelText(/^Decoder( \*)?$/)).toHaveTextContent('Not known');
    await typeAddress('77');
    await save();

    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(changes()).toEqual([
      [
        'new_digital_rolling_stock',
        {
          args: {
            ownedRollingStockId: 'trn:owned-rolling-stock:200',
            dccAddress: 77,
            decoderId: null
          }
        }
      ]
    ]);
    expect(toaster.success).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({ title: 'Address saved' })
    );
  });

  it('removes an address without speaking of a decoder that is not on record', async () => {
    answers.get_digital_rolling_stocks = [makeDigital('001', { dcc_address: 44, decoder: null })];
    await renderPage();
    const menu = screen.getByRole('button', { name: 'More actions: E.444 001' });
    await fireEvent.pointerDown(menu, { button: 0 });
    await fireEvent.click(menu);
    const item = await screen.findByRole('menuitem', { name: 'Remove address' });
    await fireEvent.pointerUp(item);
    await fireEvent.click(item);

    const dialog = await screen.findByRole('alertdialog', { name: 'Remove the address?' });
    expect(dialog).not.toHaveTextContent(/decoder/i);
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Remove address' }));
    await waitFor(() =>
      expect(toaster.success).toHaveBeenCalledExactlyOnceWith(
        expect.objectContaining({ title: 'Address removed' })
      )
    );
    expect(changes()).toEqual([clearingOf('001', null)]);
  });

  it('removes an address and keeps the decoder, from the menu', async () => {
    await renderPage();
    const menu = screen.getByRole('button', { name: 'More actions: E.444 001' });
    await fireEvent.pointerDown(menu, { button: 0 });
    await fireEvent.click(menu);
    const item = await screen.findByRole('menuitem', { name: 'Remove address' });
    await fireEvent.pointerUp(item);
    await fireEvent.click(item);
    const dialog = await screen.findByRole('alertdialog', { name: 'Remove the address?' });
    expect(dialog).toHaveTextContent('Address 44 of E.444 001 is free again.');
    expect(changes()).toEqual([]);

    answers.get_digital_rolling_stocks = [makeDigital('001', { dcc_address: null })];
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Remove address' }));

    expect(
      await screen.findByRole('button', { name: 'Set address: E.444 001' })
    ).toBeInTheDocument();
    expect(changes()).toEqual([clearingOf('001', 'trn:decoder:esu:58410')]);
    expect(screen.queryByText('44')).not.toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'E.444 001' })).toBeInTheDocument();
  });

  it('removes an address by emptying its field', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^Edit address or decoder: 44/ }));
    await waitFor(() => expect(screen.getByLabelText(/^Decoder( \*)?$/)).toBeEnabled());
    expect(screen.getByLabelText(/^DCC Address( \*)?$/)).toHaveAccessibleDescription(
      'Leave it empty to remove the address.'
    );
    await typeAddress('');
    await save();

    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(changes()).toEqual([clearingOf('001', 'trn:decoder:esu:58410')]);
  });

  it('gives an address again to a decoder that lost it', async () => {
    answers.get_digital_rolling_stocks = [makeDigital('001', { dcc_address: null })];
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Set address: E.444 001' }));
    expect(screen.getByRole('heading', { name: 'Set address' })).toBeInTheDocument();
    await waitFor(() =>
      expect(screen.getByLabelText(/^Decoder( \*)?$/)).toHaveTextContent('ESU 58410')
    );

    await save();
    expect(screen.getByText('Address must be between 1 and 9999')).toBeInTheDocument();
    await typeAddress('12');
    await save();

    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(changes()).toEqual([
      [
        'new_digital_rolling_stock',
        {
          args: {
            ownedRollingStockId: 'trn:owned-rolling-stock:001',
            dccAddress: 12,
            decoderId: 'trn:decoder:esu:58410'
          }
        }
      ]
    ]);
    expect(toaster.success).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({ title: 'Address saved' })
    );
  });

  it('sends the address with the decoder it has', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^Edit address or decoder: 44/ }));
    expect(screen.getByLabelText(/^DCC Address( \*)?$/)).toHaveValue(44);
    await waitFor(() =>
      expect(screen.getByLabelText(/^Decoder( \*)?$/)).toHaveTextContent('ESU 58410')
    );

    await typeAddress('45');
    await save();
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(changes()).toEqual([
      [
        'update_digital_rolling_stock',
        {
          args: {
            id: 'trn:owned-rolling-stock:001',
            decoderId: 'trn:decoder:esu:58410',
            dccAddress: 45
          }
        }
      ]
    ]);
  });

  it('replaces the decoder', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^Edit address or decoder: 44/ }));
    await choose('Decoder *', /ESU 59020/);
    await save();
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(changes()).toEqual([
      [
        'update_digital_rolling_stock',
        {
          args: {
            id: 'trn:owned-rolling-stock:001',
            decoderId: 'trn:decoder:esu:59020',
            dccAddress: 44
          }
        }
      ]
    ]);
  });

  it('keeps the drawer open when saving fails', async () => {
    await renderPage();
    fail('update_digital_rolling_stock', 'locked');
    await fireEvent.click(screen.getByRole('button', { name: /^Edit address or decoder: 44/ }));
    await waitFor(() => expect(screen.getByLabelText(/^Decoder( \*)?$/)).toBeEnabled());
    await typeAddress('45');
    await save();
    expect(await screen.findByText('An unexpected error occurred.')).toBeInTheDocument();
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    expect(toaster.success).not.toHaveBeenCalled();
  });

  it('says when a decoder could not be removed', async () => {
    await renderPage();
    fail('remove_decoder', 'Database error');
    const menu = screen.getByRole('button', { name: 'More actions: E.444 001' });
    await fireEvent.pointerDown(menu, { button: 0 });
    await fireEvent.click(menu);
    const item = await screen.findByRole('menuitem', { name: 'Remove decoder' });
    await fireEvent.pointerUp(item);
    await fireEvent.click(item);
    const dialog = await screen.findByRole('alertdialog');
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Remove decoder' }));
    await waitFor(() => expect(toaster.error).toHaveBeenCalledOnce());
    expect(toaster.success).not.toHaveBeenCalled();
  });

  it('asks before it removes a decoder', async () => {
    await renderPage();
    const menu = screen.getByRole('button', { name: 'More actions: E.444 001' });
    await fireEvent.pointerDown(menu, { button: 0 });
    await fireEvent.click(menu);
    const item = await screen.findByRole('menuitem', { name: 'Remove decoder' });
    await fireEvent.pointerUp(item);
    await fireEvent.click(item);

    const dialog = await screen.findByRole('alertdialog');
    expect(dialog).toHaveTextContent('address 44 is free again');
    expect(changes()).toEqual([]);
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Remove decoder' }));
    await waitFor(() =>
      expect(changes()).toEqual([
        ['remove_decoder', { args: { id: 'trn:owned-rolling-stock:001' } }]
      ])
    );
  });

  describe('decoders in stock', () => {
    const openDecoders = async () => {
      await renderPage();
      await fireEvent.click(screen.getByRole('tab', { name: 'Decoders' }));
    };

    it('does not offer a decoder that is out of stock', async () => {
      answers.get_decoder_inventory = [makeStock('59020', 0, 3), makeStock('59029', 1)];
      await renderPage();
      await fireEvent.click(screen.getByRole('button', { name: 'Install decoder: E.656 300' }));
      expect(await screen.findByText('No decoder in stock fits this vehicle.')).toBeInTheDocument();
      await fireEvent.click(screen.getByRole('button', { name: 'Record purchase' }));
      expect(await screen.findByRole('heading', { name: 'Record purchase' })).toBeInTheDocument();
    });

    it('says that the stock is empty before a vehicle is chosen', async () => {
      answers.get_decoder_inventory = [];
      await renderPage();
      await fireEvent.click(screen.getByRole('button', { name: 'Install decoder' }));
      const drawer = within(await screen.findByRole('dialog'));
      expect(await drawer.findByText('No decoders in stock')).toBeInTheDocument();
      expect(drawer.queryByText('No decoder in stock fits this vehicle.')).not.toBeInTheDocument();
    });

    it('offers any decoder in stock when the socket is not known', async () => {
      answers.get_installable_rolling_stocks = [makeInstallable('300', { dcc_interface: null })];
      await renderPage();
      await fireEvent.click(screen.getByRole('button', { name: 'Install decoder: E.656 300' }));
      await waitFor(() => expect(screen.getByLabelText(/^Decoder( \*)?$/)).toBeEnabled());
      await fireEvent.click(screen.getByLabelText(/^Decoder( \*)?$/));
      expect(await screen.findByRole('button', { name: /ESU 59029/ })).toBeInTheDocument();
      expect(screen.getByRole('button', { name: /ESU 59020.*2 available/ })).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: /ESU 58410/ })).not.toBeInTheDocument();
    });

    it('needs no stock for a decoder that came with the model', async () => {
      answers.get_decoder_inventory = [];
      await renderPage();
      await fireEvent.click(screen.getByRole('button', { name: 'Set address: E.656 200' }));
      await choose('Decoder', /ESU 58410/);
      await typeAddress('77');
      await save();
      await waitFor(() => expect(changes()).toHaveLength(1));
    });

    it('lists the stock and the purchases', async () => {
      await openDecoders();
      const row = screen.getByRole('row', { name: /ESU 59020/ });
      expect(
        within(row)
          .getAllByRole('cell')
          .map((cell) => cell.textContent)
      ).toEqual([expect.any(String), '2', '1', '3']);
      expect(screen.getByText('€25.00 each')).toBeInTheDocument();
      expect(screen.getAllByText('€75.00')).not.toHaveLength(0);
    });

    it('can record a purchase before any vehicle is digital', async () => {
      answers.get_digital_rolling_stocks = [];
      answers.get_installable_rolling_stocks = [];
      answers.get_decoder_inventory = [];
      answers.get_decoder_purchases = [];
      await openDecoders();
      expect(screen.getByText('No decoders in stock')).toBeInTheDocument();
      await fireEvent.click(screen.getByRole('button', { name: 'Record purchase' }));

      await choose('Decoder *', /ESU 59020/);
      await fireEvent.input(screen.getByLabelText('Quantity *'), { target: { value: '3' } });
      const price = screen.getByLabelText(/^Unit Price/);
      await fireEvent.input(price, { target: { value: '25' } });
      await fireEvent.blur(price);
      expect(screen.getByLabelText('Seller')).toHaveTextContent('No seller specified');
      await fireEvent.click(screen.getByRole('button', { name: 'Add purchase' }));
      await waitFor(() => expect(changes()).toHaveLength(1));
      expect(changes()[0]).toEqual([
        'add_decoder_purchase',
        {
          args: {
            decoderId: 'trn:decoder:esu:59020',
            quantity: 3,
            unitPrice: { amount: 2500, currency: 'EUR' },
            sellerId: null,
            purchaseDate: expect.stringMatching(/^\d{4}-\d{2}-\d{2}$/)
          }
        }
      ]);
    });

    it('adds a seller without leaving the purchase', async () => {
      answers.create_seller = { id: 'trn:seller:fair', name: 'Fair' };
      await openDecoders();
      await chooseAction(/^More actions: .*,/, 'Edit purchase');
      await waitFor(() => expect(screen.getByLabelText('Seller')).toBeEnabled());
      await fireEvent.click(screen.getByRole('button', { name: 'Add seller' }));
      const quickAdd = within(await screen.findByRole('dialog', { name: 'Add seller' }));
      await fireEvent.input(quickAdd.getByLabelText('Name *'), { target: { value: 'Fair' } });
      await fireEvent.click(quickAdd.getByRole('button', { name: 'Save' }));
      await waitFor(() => expect(screen.getByLabelText('Seller')).toHaveTextContent('Fair'));

      await save();
      await waitFor(() => expect(changes()).toHaveLength(2));
      expect(changes()[1]).toEqual([
        'update_decoder_purchase',
        expect.objectContaining({ args: expect.objectContaining({ sellerId: 'trn:seller:fair' }) })
      ]);
    });

    it('cannot save a purchase when the sellers were not loaded', async () => {
      await openDecoders();
      fail('get_sellers', 'Sellers unavailable');
      await chooseAction(/^More actions: .*,/, 'Edit purchase');
      expect(await screen.findByText('Could not load the form')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Save' })).toBeDisabled();

      answers.get_sellers = [];
      invoke.mockImplementation((name: string) => Promise.resolve(answers[name]));
      await fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
      expect(await screen.findByLabelText('Quantity *')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Save' })).toBeEnabled();
    });

    it('corrects a purchase, but keeps the units that are installed', async () => {
      await openDecoders();
      await chooseAction(/^More actions: .*,/, 'Edit purchase');
      await waitFor(() => expect(screen.getByLabelText('Decoder *')).toBeEnabled());
      const quantity = screen.getByLabelText('Quantity *');
      await fireEvent.input(quantity, { target: { value: '0' } });
      await save();
      expect(screen.getByText('Quantity must be greater than 0')).toBeInTheDocument();

      answers.get_decoder_inventory = [makeStock('59020', 0, 1)];
      await fireEvent.input(quantity, { target: { value: '1' } });
      await save();
      await waitFor(() => expect(changes()).toHaveLength(1));
      expect(changes()[0]).toEqual([
        'update_decoder_purchase',
        {
          purchaseId: 'trn:decoder-purchase:59020',
          args: expect.objectContaining({ quantity: 1 })
        }
      ]);
    });

    it('refuses to delete a purchase whose decoders are installed', async () => {
      await openDecoders();
      await chooseAction(/^More actions: .*,/, 'Delete purchase');
      const dialog = await screen.findByRole('alertdialog');
      await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete purchase' }));
      expect(toaster.error).toHaveBeenCalledWith({
        title: 'These decoders are installed: remove them from the vehicles first.'
      });
      expect(changes()).toEqual([]);
    });

    it('deletes a purchase that is not in use', async () => {
      answers.get_decoder_inventory = [makeStock('59020', 3)];
      await openDecoders();
      await chooseAction(/^More actions: .*,/, 'Delete purchase');
      const dialog = await screen.findByRole('alertdialog');
      await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete purchase' }));
      await waitFor(() =>
        expect(changes()).toEqual([
          ['delete_decoder_purchase', { purchaseId: 'trn:decoder-purchase:59020' }]
        ])
      );
    });
  });
});

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const safeInvokeMock = vi.hoisted(() => vi.fn());
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('$lib/services', () => ({
  safeInvoke: safeInvokeMock,
  getErrorMessage: (error: { message: string }) => error.message
}));
vi.mock('$lib/toaster', () => ({ toaster }));
vi.mock('$lib/utils/model-image', () => ({ loadModelImage: vi.fn().mockResolvedValue(null) }));

import DigitalPage from '../../routes/digital-dcc/+page.svelte';
import { makeDigital, makeInstallable } from '../lib/features/digital-roster/fixtures';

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
  safeInvokeMock.mock.calls.filter(([command]) => !String(command).startsWith('get_'));

function fail(command: string, message: string) {
  const answer = safeInvokeMock.getMockImplementation();
  safeInvokeMock.mockImplementation((name: string) =>
    name === command ? Promise.resolve({ ok: false, error: { message } }) : answer?.(name)
  );
}

async function renderPage() {
  render(DigitalPage);
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());
}

async function choose(field: string, option: RegExp) {
  await waitFor(() => expect(screen.getByLabelText(field)).toBeEnabled());
  await fireEvent.click(screen.getByLabelText(field));
  await fireEvent.click(await screen.findByRole('button', { name: option }));
}

const typeAddress = (value: string) =>
  fireEvent.input(screen.getByLabelText('DCC Address'), { target: { value } });
const save = () => fireEvent.click(screen.getByRole('button', { name: 'Save' }));

describe('routes/digital-dcc/+page.svelte', () => {
  it('asks for the vehicles in the language in use', async () => {
    await renderPage();
    expect(safeInvokeMock).toHaveBeenCalledWith('get_digital_rolling_stocks', { lang: 'en' });
    expect(safeInvokeMock).toHaveBeenCalledWith('get_installable_rolling_stocks', { lang: 'en' });
  });

  beforeEach(() => {
    vi.clearAllMocks();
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
      get_manufacturers: [{ id: 'trn:manufacturer:esu', name: 'ESU' }]
    };
    safeInvokeMock.mockImplementation((command: string) =>
      Promise.resolve({ ok: true, data: answers[command] ?? null })
    );
  });

  it('announces that the roster is loading', () => {
    safeInvokeMock.mockReturnValue(new Promise(() => {}));
    render(DigitalPage);
    expect(screen.getByRole('status', { name: 'Loading the digital roster...' })).toBeVisible();
  });

  it('shows a failed load and tries again', async () => {
    const answer = safeInvokeMock.getMockImplementation();
    fail('get_digital_summary', 'Database error');
    render(DigitalPage);
    expect(await screen.findByRole('alert')).toHaveTextContent('Database error');

    safeInvokeMock.mockImplementation(answer!);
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
    await fireEvent.click(screen.getByRole('button', { name: 'Clear filter' }));
    expect(screen.getAllByRole('link')).toHaveLength(3);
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
    await choose('Vehicle', /E.656 400/);
    await choose('Decoder', /ESU 59020/);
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
    await waitFor(() => expect(screen.getByLabelText('Decoder')).toBeEnabled());
    await fireEvent.click(screen.getByLabelText('Decoder'));
    expect(await screen.findByRole('button', { name: /ESU 59020/ })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /ESU 59029/ })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /ESU 59110/ })).not.toBeInTheDocument();
  });

  it('asks for what is missing and checks the range of the address', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Install decoder' }));
    await waitFor(() => expect(screen.getByLabelText('Decoder')).toBeEnabled());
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

  it('sends only what changed when editing', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^Edit address or decoder: 44/ }));
    expect(screen.getByLabelText('DCC Address')).toHaveValue(44);
    await waitFor(() => expect(screen.getByLabelText('Decoder')).toHaveTextContent('ESU 58410'));

    await typeAddress('45');
    await save();
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(changes()).toEqual([
      ['change_dcc_address', { args: { id: 'trn:owned-rolling-stock:001', newDccAddress: 45 } }]
    ]);
  });

  it('replaces the decoder', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^Edit address or decoder: 44/ }));
    await choose('Decoder', /ESU 59020/);
    await save();
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(changes()).toEqual([
      [
        'change_decoder',
        { args: { id: 'trn:owned-rolling-stock:001', decoderId: 'trn:decoder:esu:59020' } }
      ]
    ]);
  });

  it('keeps the drawer open when saving fails', async () => {
    await renderPage();
    fail('change_dcc_address', 'DCC address 45 is already in use');
    await fireEvent.click(screen.getByRole('button', { name: /^Edit address or decoder: 44/ }));
    await waitFor(() => expect(screen.getByLabelText('Decoder')).toBeEnabled());
    await typeAddress('45');
    await save();
    expect(await screen.findByText('DCC address 45 is already in use')).toBeInTheDocument();
    expect(screen.getByRole('dialog')).toBeInTheDocument();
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
});

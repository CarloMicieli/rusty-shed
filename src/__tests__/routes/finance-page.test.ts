import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

const commands = vi.hoisted(() => ({
  getBudgetBootstrap: vi.fn(),
  getCollection: vi.fn(),
  getExtraBudgets: vi.fn(),
  setBudgetConfig: vi.fn(),
  addExtraBudget: vi.fn(),
  removeExtraBudget: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
const invoke = vi.hoisted(() => vi.fn());

vi.mock('#lib/features/collecting/CollectionState.svelte.ts', async (importOriginal) =>
  (await import('../mocks/collection-context')).withCollectionContext(importOriginal)
);
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/state/global-drawers.svelte.ts', async (importOriginal) =>
  (await import('../mocks/global-drawers')).withGlobalDrawers(importOriginal)
);
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
import { settingsState } from '#lib/state/settings.svelte.ts';
import FinancePage from '../../routes/finance/+page.svelte';
import { makeBootstrap, makeConfig, makeExtra, makeRecord } from '../lib/features/budget/fixtures';

const now = new Date();
const year = now.getFullYear();
const month = now.getMonth() + 1;

const records = Array.from({ length: 12 }, (_, index) => makeRecord({ year, month: index + 1 }));
records[month - 1] = makeRecord({
  year,
  month,
  available: 10000,
  actualSpend: 2500,
  remaining: 7500
});

const renderPage = async () => {
  render(FinancePage);
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());
};
const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));
const card = (title: string) => screen.getByRole('heading', { name: title }).parentElement!;

async function enterAmount(value: string) {
  const input = screen.getByRole('textbox', { name: /Amount/ });
  await fireEvent.input(input, { target: { value } });
  await fireEvent.blur(input);
}

beforeEach(() => {
  vi.resetAllMocks();
  settingsState.settings.currency = 'EUR';
  commands.getBudgetBootstrap.mockResolvedValue(makeBootstrap(makeConfig(), records));
  commands.getExtraBudgets.mockResolvedValue([makeExtra({ year })]);
});

describe('routes/finance/+page.svelte', () => {
  it('shows what is left this month and this year', async () => {
    await renderPage();
    expect(card('Left this month')).toHaveTextContent('€75.00');
    expect(card(`Left in ${year}`)).toHaveTextContent('€1,175.00');
    expect(screen.getAllByText('€25.00 spent of €100.00').length).toBeGreaterThan(0);
  });

  it('splits the spending into models and accessories', async () => {
    const split = [...records];
    split[month - 1] = makeRecord({
      year,
      month,
      actualSpend: 2500,
      accessoriesSpend: 1000,
      remaining: 7500
    });
    commands.getBudgetBootstrap.mockResolvedValue(makeBootstrap(makeConfig(), split));
    await renderPage();
    const sources = 'Models €15.00 · Accessories €10.00';
    for (const title of ['Left this month', `Left in ${year}`]) {
      expect(card(title).parentElement).toHaveTextContent(sources);
    }
    expect(document.querySelector('tr[aria-current="date"]')).toHaveTextContent(sources);
    // The other months have no accessories to tell apart
    expect(document.querySelectorAll('tbody tr:not([aria-current])')[0]).not.toHaveTextContent(
      'Accessories'
    );
  });

  it('lets the sources of a month wrap, so that the table fits the page', async () => {
    const split = [...records];
    split[month - 1] = makeRecord({ year, month, actualSpend: 2500, accessoriesSpend: 1000 });
    commands.getBudgetBootstrap.mockResolvedValue(makeBootstrap(makeConfig(), split));
    await renderPage();
    const row = within(document.querySelector<HTMLElement>('tr[aria-current="date"]')!);
    const sources = row.getAllByText(/^Accessories €10\.00/);
    expect(sources).toHaveLength(2);
    for (const source of sources) expect(source.closest('.whitespace-nowrap')).toBeNull();
    // The amounts still stay on one line
    expect(row.getByText('€25.00')).toHaveClass('whitespace-nowrap');
  });

  it('shows the spare parts apart, leaving out what nothing was spent on', async () => {
    const split = [...records];
    split[month - 1] = makeRecord({ year, month, actualSpend: 1600, sparePartsSpend: 1600 });
    commands.getBudgetBootstrap.mockResolvedValue(makeBootstrap(makeConfig(), split));
    await renderPage();
    const sources = card('Left this month').parentElement!;
    expect(sources).toHaveTextContent('Spare parts €16.00');
    expect(sources).not.toHaveTextContent('Models €');
    expect(sources).not.toHaveTextContent('Accessories €');
  });

  it('does not split the spending when there are no accessories', async () => {
    await renderPage();
    expect(screen.queryByText(/Accessories €/)).not.toBeInTheDocument();
  });

  it('shows decoders on their own, and leaves out what nothing was spent on', async () => {
    commands.getBudgetBootstrap.mockResolvedValue(
      makeBootstrap(null, [], [4200, 900], [1200], [1000, 900])
    );
    await renderPage();
    expect(card(`Spent in ${year}`)).toHaveTextContent(
      'Models €20.00 · Accessories €12.00 · Decoders €19.00'
    );
    const february = screen.getByRole('row', { name: /February/ });
    expect(february).toHaveTextContent('Decoders €9.00');
    expect(february).not.toHaveTextContent('Models');
    expect(february).not.toHaveTextContent('Accessories');
  });

  it('splits the spending without a budget too', async () => {
    commands.getBudgetBootstrap.mockResolvedValue(makeBootstrap(null, [], [4200], [1200]));
    await renderPage();
    const sources = 'Models €30.00 · Accessories €12.00';
    expect(card(`Spent in ${year}`)).toHaveTextContent(sources);
    expect(screen.getByRole('row', { name: /January/ })).toHaveTextContent(sources);
  });

  it('says when the month is over budget, without a negative amount', async () => {
    const over = [...records];
    over[month - 1] = makeRecord({ year, month, actualSpend: 13000, remaining: -3000 });
    commands.getBudgetBootstrap.mockResolvedValue(makeBootstrap(makeConfig(), over));
    await renderPage();
    expect(card('Over budget this month')).toHaveTextContent('€30.00');
    expect(screen.queryByText('Left this month')).not.toBeInTheDocument();
  });

  it('marks the current month, and only in the current year', async () => {
    await renderPage();
    const current = () => document.querySelectorAll('tr[aria-current="date"]');
    expect(current()).toHaveLength(1);
    expect(current()[0]).toHaveTextContent('€75.00');

    await click(String(year - 1));
    await screen.findByRole('heading', { name: `Left in ${year - 1}` });
    expect(commands.getBudgetBootstrap).toHaveBeenLastCalledWith({ year: year - 1 });
    expect(current()).toHaveLength(0);
    expect(screen.queryByText('Left this month')).not.toBeInTheDocument();
  });

  const picker = () => within(screen.getByRole('group', { name: 'Year' }));
  const olderYears = () => picker().queryByRole('combobox', { name: 'Older years' });
  const yearButtons = () => picker().getAllByRole('button');

  async function openOlderYears() {
    const user = userEvent.setup();
    olderYears()!.focus();
    await user.keyboard('{Enter}');
    const options = await screen.findAllByRole('option');
    return { user, options: options.map((option) => option.textContent.trim()) };
  }

  it('has buttons for the last six years, and a list of the older ones with purchases', async () => {
    commands.getBudgetBootstrap.mockResolvedValue({
      ...makeBootstrap(makeConfig(), records),
      spendingYears: [year, year - 20, year - 7]
    });
    await renderPage();
    const recent = [0, 1, 2, 3, 4, 5].map((ago) => String(year - ago));
    const older = [year - 7, year - 20].map(String);
    expect(yearButtons().map((button) => button.textContent.trim())).toEqual(recent);
    expect(olderYears()).toHaveTextContent('Older years');

    const { user, options } = await openOlderYears();
    expect(options).toEqual(older);
    await user.keyboard('{ArrowDown}{Enter}');
    await screen.findByRole('heading', { name: `Left in ${year - 20}` });
    expect(commands.getBudgetBootstrap).toHaveBeenLastCalledWith({ year: year - 20 });
    expect(olderYears()).toHaveTextContent(String(year - 20));
    for (const button of yearButtons()) expect(button).toHaveAttribute('aria-pressed', 'false');

    // The years to choose from stay the same
    expect(yearButtons().map((button) => button.textContent.trim())).toEqual(recent);
    expect((await openOlderYears()).options).toEqual(older);
    await user.keyboard('{Escape}');

    await click(String(year - 1));
    await screen.findByRole('heading', { name: `Left in ${year - 1}` });
    expect(olderYears()).toHaveTextContent('Older years');
    expect(picker().getByRole('button', { pressed: true })).toHaveTextContent(String(year - 1));
  });

  it('has no list of older years when there are none', async () => {
    commands.getBudgetBootstrap.mockResolvedValue({
      ...makeBootstrap(makeConfig(), records),
      spendingYears: [year, year - 5]
    });
    await renderPage();
    expect(yearButtons()).toHaveLength(6);
    expect(olderYears()).not.toBeInTheDocument();
  });

  it('ignores a slower answer about another year', async () => {
    await renderPage();
    let answer: (value: unknown) => void = () => {};
    commands.getBudgetBootstrap.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
    await click(String(year - 1));
    await click(String(year - 2));
    await screen.findByRole('heading', { name: `Left in ${year - 2}` });
    answer(makeBootstrap(makeConfig(), records));
    await new Promise((resolve) => setTimeout(resolve));
    expect(screen.getByRole('heading', { name: `Left in ${year - 2}` })).toBeInTheDocument();
  });

  it('shows new numbers after a purchase', async () => {
    await renderPage();
    const after = records.map((record) =>
      record.month === month ? { ...record, actualSpend: 4000, remaining: 6000 } : record
    );
    commands.getBudgetBootstrap.mockResolvedValue(makeBootstrap(makeConfig(), after));
    getGlobalDrawers().announceSaved('purchase');
    await waitFor(() => expect(card('Left this month')).toHaveTextContent('€60.00'));
  });

  it('offers to set up the first budget in the currency of the settings', async () => {
    settingsState.settings.currency = 'USD';
    commands.getBudgetBootstrap.mockResolvedValue(makeBootstrap(null));
    await renderPage();
    expect(screen.queryByRole('table')).not.toBeInTheDocument();
    await click('Set up budget');
    await fireEvent.click(screen.getByRole('radio', { name: 'Yearly' }));
    await enterAmount('1200');
    expect(screen.getByText('$100.00 a month')).toBeInTheDocument();
    await click('Save');
    // Without a currency, the backend takes it from the settings
    await waitFor(() =>
      expect(commands.setBudgetConfig).toHaveBeenCalledWith({ mode: 'YEARLY', baseAmount: 120000 })
    );
  });

  it('shows the spending without a budget', async () => {
    commands.getBudgetBootstrap.mockResolvedValue(makeBootstrap(null, [], [4200]));
    await renderPage();
    expect(card(`Spent in ${year}`)).toHaveTextContent('€42.00');
    const january = within(screen.getByRole('row', { name: /January/ }));
    expect(january.getByText('€42.00')).toBeInTheDocument();
    expect(screen.queryByRole('columnheader', { name: 'Remaining' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: String(year - 1) })).not.toBeInTheDocument();
  });

  it('shows only the spending of a year before the budget', async () => {
    await renderPage();
    commands.getBudgetBootstrap.mockResolvedValue({
      ...makeBootstrap(null, [], [4200]),
      config: makeConfig()
    });
    await click(String(year - 1));
    await screen.findByRole('heading', { name: `Spent in ${year - 1}` });

    expect(card(`Spent in ${year - 1}`)).toHaveTextContent('€42.00');
    expect(screen.getByText(`There was no budget in ${year - 1}.`)).toBeInTheDocument();
    expect(screen.queryByRole('columnheader', { name: 'Remaining' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Add extra budget' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Set up budget' })).not.toBeInTheDocument();
  });

  it('opens the other years without a budget too', async () => {
    commands.getBudgetBootstrap.mockResolvedValue({
      ...makeBootstrap(null, [], [4200]),
      spendingYears: [year, year - 7]
    });
    await renderPage();
    const { user } = await openOlderYears();
    await user.keyboard('{Enter}');
    expect(await screen.findByRole('heading', { name: `Spent in ${year - 7}` })).toBeVisible();
  });

  it('edits the budget from its current values and shows the new numbers', async () => {
    await renderPage();
    await click('Edit budget');
    expect(screen.getByRole('textbox', { name: /Amount/ })).toHaveValue('100.00');
    await enterAmount('0');
    await click('Save');
    expect(screen.getByText('Enter an amount above zero')).toBeInTheDocument();
    expect(commands.setBudgetConfig).not.toHaveBeenCalled();
    await waitFor(() => expect(screen.getByRole('textbox', { name: /Amount/ })).toHaveFocus());

    const before = commands.getBudgetBootstrap.mock.calls.length;
    await enterAmount('150');
    await click('Save');
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(commands.setBudgetConfig).toHaveBeenCalledWith({ mode: 'MONTHLY', baseAmount: 15000 });
    expect(commands.getBudgetBootstrap.mock.calls.length).toBe(before + 1);
  });

  it('warns when saving would change the currency', async () => {
    settingsState.settings.currency = 'USD';
    await renderPage();
    await click('Edit budget');
    expect(screen.getByText(/This budget is in EUR/)).toHaveTextContent('USD');
  });

  it('adds an extra to a month, in the currency of the budget', async () => {
    settingsState.settings.currency = 'USD';
    await renderPage();
    await click('Add extra budget');
    await enterAmount('20');
    await fireEvent.input(screen.getByRole('textbox', { name: /Reason/ }), {
      target: { value: ' Gift ' }
    });
    await click('Save');
    await waitFor(() =>
      expect(commands.addExtraBudget).toHaveBeenCalledWith({
        year,
        month,
        amount: 2000,
        reason: 'Gift',
        currency: 'EUR'
      })
    );
  });

  it('shows in the drawer why the extra could not be saved', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.addExtraBudget.mockRejectedValue({ DatabaseError: { message: 'locked' } });
    await renderPage();
    await click('Add extra budget');
    await enterAmount('20');
    await click('Save');
    const drawer = within(screen.getByRole('dialog'));
    expect(await drawer.findByText("The database can't be read or changed.")).toBeInTheDocument();
    expect(toaster.error).not.toHaveBeenCalled();

    commands.addExtraBudget.mockResolvedValue(null);
    await click('Save');
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(toaster.success).toHaveBeenCalledOnce();
  });

  it('shows in the drawer why the budget could not be saved', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.setBudgetConfig.mockRejectedValue({ DatabaseError: { message: 'locked' } });
    await renderPage();
    await click('Edit budget');
    await click('Save');
    const drawer = within(screen.getByRole('dialog'));
    expect(await drawer.findByText("The database can't be read or changed.")).toBeInTheDocument();
    expect(toaster.success).not.toHaveBeenCalled();
  });

  it('tells when an extra could not be removed', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.removeExtraBudget.mockRejectedValue({ DatabaseError: { message: 'locked' } });
    await renderPage();
    await click(/^Remove extra budget: February/);
    await click('Delete');
    await waitFor(() => expect(toaster.error).toHaveBeenCalledOnce());
    expect(toaster.success).not.toHaveBeenCalled();
    expect(screen.getByText('Birthday gift')).toBeInTheDocument();
  });

  it('removes an extra after a confirmation', async () => {
    await renderPage();
    expect(screen.getByText('Birthday gift')).toBeInTheDocument();
    await click(/^Remove extra budget: February/);
    expect(commands.removeExtraBudget).not.toHaveBeenCalled();
    await click('Delete');
    await waitFor(() => expect(commands.removeExtraBudget).toHaveBeenCalledWith({ id: 'extra-1' }));
  });

  it('can retry after a failure, instead of asking for a budget', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.getBudgetBootstrap.mockRejectedValueOnce({ DatabaseError: { message: 'locked' } });
    await renderPage();
    expect(await screen.findByRole('alert')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Set up budget' })).not.toBeInTheDocument();
    await click('Retry');
    expect(await screen.findByRole('heading', { name: 'Left this month' })).toBeInTheDocument();
  });
});

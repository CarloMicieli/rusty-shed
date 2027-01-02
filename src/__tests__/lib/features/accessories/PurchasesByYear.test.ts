import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import type { Currency } from '#lib/bindings.ts';
import { PurchasesByYear, type PurchaseRow } from '#lib/features/accessories/index.ts';

const row = (id: string, date: string, more: Partial<PurchaseRow> = {}): PurchaseRow => ({
  id,
  title: `Track ${id}`,
  quantity: 1,
  date,
  sellerId: 'a',
  sellerName: 'Seller A',
  price: { amount: 1000, currency: 'EUR' },
  ...more
});
const price = (amount: number, currency: Currency = 'EUR') => ({ price: { amount, currency } });
const inYears = (...years: number[]) => years.map((year) => row(String(year), `${year}-05-01`));

const handlers = { onEdit: vi.fn(), onDelete: vi.fn() };
const show = (purchases: PurchaseRow[]) =>
  render(PurchasesByYear, { props: { purchases, ...handlers } });
const headings = () =>
  screen.queryAllByRole('heading', { level: 3 }).map((heading) => heading.textContent.trim());
const blocks = () =>
  screen.getAllByRole('heading', { level: 3 }).map((heading) => heading.closest('li')!);
const yearButtons = () =>
  within(screen.getByRole('group', { name: 'Year' }))
    .getAllByRole('button', { name: /^\d+$/ })
    .map((button) => button.textContent.trim());
const selectedYear = () => screen.getByRole('button', { pressed: true }).textContent.trim();

describe('PurchasesByYear', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
  });

  it('puts the lines of the same day and seller in one block, with its total', () => {
    show([
      row('1', '2026-11-12', price(900)),
      row('2', '2026-03-01', price(100)),
      row('3', '2026-11-12', price(7550)),
      // Another seller of the same name
      row('4', '2026-11-12', { sellerId: 'b', ...price(200) }),
      row('5', '2026-11-12', { sellerId: null, sellerName: null, ...price(300) }),
      row('6', '2026-11-12', { sellerId: null, sellerName: null, ...price(400) })
    ]);
    const [first, second, third, last] = blocks();
    expect(blocks()).toHaveLength(4);
    expect(
      within(first)
        .getAllByText(/Track/)
        .map((line) => line.textContent.trim())
    ).toEqual(['1 × Track 1', '1 × Track 3']);
    expect(first).toHaveTextContent(/Seller A\s*€84\.50/);
    expect(second).toHaveTextContent(/Seller A\s*€2\.00/);
    expect(third).not.toHaveTextContent('Seller');
    expect(third).toHaveTextContent('€7.00');
    expect(last).toHaveTextContent('Track 2');
  });

  it('shows one total for each currency, in a block and in the year', () => {
    show([
      row('1', '2026-11-12', price(900)),
      row('2', '2026-11-12', price(500, 'USD')),
      row('3', '2026-01-01', price(100))
    ]);
    expect(blocks()[0]).toHaveTextContent('€9.00 + $5.00');
    expect(screen.getByText('€10.00 + $5.00')).toBeInTheDocument();
  });

  it('opens the latest year with purchases, and has a menu only for more than four', async () => {
    show(inYears(2019, 2024, 2021, 2022, 2015, 2020));
    expect(yearButtons()).toEqual(['2024', '2022', '2021', '2020']);
    expect(selectedYear()).toBe('2024');
    expect(headings()).toHaveLength(1);
    expect(screen.getByLabelText('Older years')).toBeInTheDocument();

    await fireEvent.click(screen.getByRole('button', { name: '2021' }));
    expect(screen.getByText(/Track 2021/)).toBeInTheDocument();
    expect(screen.queryByText(/Track 2024/)).not.toBeInTheDocument();
    expect(screen.getByText(/Total 2021/)).toBeInTheDocument();
  });

  it.each([[[2024]], [[2024, 2023, 2022, 2021]]])('has no menu for the years %j', (years) => {
    show(inYears(...years));
    expect(yearButtons()).toEqual(years.map(String));
    expect(screen.queryByLabelText('Older years')).not.toBeInTheDocument();
  });

  it('shows the message, without years, when nothing was bought', () => {
    show([]);
    expect(screen.getByText('No purchases recorded yet')).toBeInTheDocument();
    expect(screen.queryByRole('group', { name: 'Year' })).not.toBeInTheDocument();
  });

  it('keeps the chosen year after a change, unless it has no purchases left', async () => {
    const { rerender } = show(inYears(2024, 2023, 2022));
    await fireEvent.click(screen.getByRole('button', { name: '2023' }));
    await rerender({ purchases: inYears(2025, 2024, 2023, 2022) });
    expect(selectedYear()).toBe('2023');
    await rerender({ purchases: inYears(2025, 2022) });
    expect(selectedYear()).toBe('2025');
    await rerender({ purchases: [] });
    expect(headings()).toEqual([]);
  });
});

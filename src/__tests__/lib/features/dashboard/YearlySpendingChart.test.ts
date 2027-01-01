import { describe, expect, it, vi } from 'vitest';
import { render, screen, within } from '@testing-library/svelte';
import type { YearlySpendingPoint } from '#lib/bindings.ts';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

import YearlySpendingChart from '#lib/features/dashboard/components/YearlySpendingChart.svelte';

const point = (
  year: number,
  amount = 0,
  accessories = 0,
  decoders = 0,
  spareParts = 0,
  publications = 0
): YearlySpendingPoint => ({
  year,
  amount,
  accessoriesAmount: accessories,
  decodersAmount: decoders,
  sparePartsAmount: spareParts,
  publicationsAmount: publications,
  currency: 'EUR'
});

const spending = [
  point(2025, 30_000, 0, 10_000),
  point(2024, 10_000),
  point(2023, 20_000, 20_000),
  point(2022),
  point(2021, 40_000, 10_000, 5_000)
];

describe('YearlySpendingChart', () => {
  it('draws a bar for each year, as high as its total', () => {
    const { container } = render(YearlySpendingChart, { spending, currency: 'EUR' });
    const bars = [...container.querySelectorAll<HTMLElement>('[data-year]')];
    expect(bars.map((bar) => [bar.dataset.year, bar.style.height])).toEqual([
      ['2025', '75%'],
      ['2024', '25%'],
      ['2023', '50%'],
      ['2022', '0%'],
      ['2021', '100%']
    ]);
  });

  it('splits the bars by category, in the same color every year', () => {
    render(YearlySpendingChart, { spending, currency: 'EUR' });
    const models = screen.getByTitle('2021, Models: €250.00');
    const accessories = screen.getByTitle('2021, Accessories: €100.00');
    const decoders = screen.getByTitle('2021, Decoders: €50.00');
    expect([models, accessories, decoders].map((part) => part.style.flexGrow)).toEqual([
      '25000',
      '10000',
      '5000'
    ]);
    expect(new Set([models, accessories, decoders].map((part) => part.className)).size).toBe(3);

    expect(screen.getByTitle('2025, Models: €200.00').className).toBe(models.className);
    expect(screen.getByTitle('2023, Accessories: €200.00').className).toBe(accessories.className);
    expect(screen.getByTitle('2025, Decoders: €100.00').className).toBe(decoders.className);
    expect(screen.queryByTitle(/^2023, Models/)).not.toBeInTheDocument();
  });

  it('has a legend and a table with the same amounts', () => {
    render(YearlySpendingChart, { spending, currency: 'EUR' });
    const legend = within(screen.getByRole('list')).getAllByRole('listitem');
    expect(legend.map((item) => item.textContent?.trim())).toEqual([
      'Models',
      'Accessories',
      'Decoders',
      'Spare parts',
      'Publications'
    ]);
    expect(screen.getAllByRole('rowheader').map((year) => year.textContent)).toEqual([
      '2025',
      '2024',
      '2023',
      '2022',
      '2021'
    ]);
    expect(
      screen.getByRole('row', { name: '2021 €250.00 €100.00 €50.00 €0.00 €0.00 €400.00' })
    ).toBeInTheDocument();
  });

  it('shows spare parts and publications apart from the models', () => {
    render(YearlySpendingChart, {
      spending: [point(2025, 40_000, 0, 0, 10_000, 30_000)],
      currency: 'EUR'
    });
    expect(screen.getByTitle('2025, Spare parts: €100.00')).toBeInTheDocument();
    expect(screen.getByTitle('2025, Publications: €300.00')).toBeInTheDocument();
    expect(screen.queryByTitle(/^2025, Models/)).not.toBeInTheDocument();
  });

  it('stays as an empty chart when nothing was spent', () => {
    const { container } = render(YearlySpendingChart, {
      spending: [point(2025), point(2024)],
      currency: 'EUR'
    });
    const chart = within(screen.getByRole('region', { name: 'Spending by year' }));
    expect(chart.getAllByText(/^20\d\d$/, { selector: 'span' }).map((y) => y.textContent)).toEqual([
      '2025',
      '2024'
    ]);
    expect(chart.getAllByRole('listitem')).toHaveLength(5);
    expect(chart.getByText('€0')).toBeInTheDocument();
    expect(chart.getByText('€1')).toBeInTheDocument();

    const bars = [...container.querySelectorAll<HTMLElement>('[data-year]')];
    expect(bars.map((bar) => [bar.style.height, bar.style.minHeight])).toEqual([
      ['0%', ''],
      ['0%', '']
    ]);
    expect(container.querySelector('[data-year] > *')).toBeNull();
  });
});

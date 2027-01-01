import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

import BudgetCard from '#lib/features/dashboard/components/BudgetCard.svelte';

const show = (remainingAmount: number | null, totalAvailable: number | null) =>
  render(BudgetCard, { budget: { remainingAmount, totalAvailable, currency: 'EUR' } });

const amount = (label: string) => screen.getByText(label).nextElementSibling;
const barWidth = (container: HTMLElement) =>
  container.querySelector<HTMLElement>('[data-budget-bar]')?.style.width;

describe('BudgetCard', () => {
  beforeEach(() => {
    vi.useFakeTimers({ now: new Date(2026, 5, 15), toFake: ['Date'] });
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it('shows what is left of the budget of the month', () => {
    const { container } = show(7_500, 20_000);
    const card = screen.getByRole('region', { name: 'Left to spend in June' });
    expect(card).toHaveTextContent('€75.00');
    expect(amount('Spent this month')).toHaveTextContent('€125.00');
    expect(amount('Budget for June')).toHaveTextContent('€200.00');
    expect(barWidth(container)).toBe('62.5%');
    expect(screen.getByRole('link', { name: 'Open Finance' })).toHaveAttribute('href', '/finance');
  });

  it('is within budget when exactly all of it is spent', () => {
    const { container } = show(0, 20_000);
    expect(screen.getByRole('region', { name: 'Left to spend in June' })).toBeInTheDocument();
    expect(barWidth(container)).toBe('100%');
  });

  it('says by how much the month is over budget, without a minus', () => {
    const { container } = show(-5_000, 20_000);
    const card = screen.getByRole('region', { name: 'Over budget in June' });
    expect(card).toHaveTextContent('€50.00');
    expect(card).not.toHaveTextContent('-');
    expect(amount('Spent this month')).toHaveTextContent('€250.00');
    expect(barWidth(container)).toBe('100%');
  });

  it('offers to set a budget when there is none', () => {
    const { container } = show(null, null);
    expect(screen.getByRole('region', { name: 'Monthly budget' })).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Set a budget' })).toHaveAttribute('href', '/finance');
    expect(barWidth(container)).toBeUndefined();
  });
});

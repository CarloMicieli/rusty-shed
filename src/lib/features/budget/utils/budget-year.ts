import type { BudgetBootstrapDto, BudgetConfigDto, Currency, ExtraBudgetDto } from '$lib/bindings';

/** Amounts are in cents, like everywhere else */
export interface BudgetMonth {
  /** 1 to 12 */
  month: number;
  /** Models, accessories and decoders together */
  spent: number;
  /** The part of `spent` that went on accessories */
  accessories: number;
  /** The part of `spent` that went on decoders */
  decoders: number;
  /** Null when no budget is set */
  budget: {
    available: number;
    remaining: number;
    extra: number;
    carriedOver: number;
  } | null;
}

/** Everything the Finance page shows about one year */
export interface BudgetYear {
  year: number;
  currency: Currency;
  config: BudgetConfigDto | null;
  months: BudgetMonth[];
  extras: ExtraBudgetDto[];
}

export interface BudgetTotal {
  spent: number;
  /** The part of `spent` that went on accessories */
  accessories: number;
  /** The part of `spent` that went on decoders */
  decoders: number;
  budget: number;
  /** Negative when over budget */
  remaining: number;
}

/** The plain destructive red is too dark to read on the dark theme */
export const overBudgetText =
  'text-[color:color-mix(in_oklab,var(--destructive),var(--foreground)_40%)]';

export function toBudgetYear(
  year: number,
  { config, dashboardSummary, monthlyRecords }: BudgetBootstrapDto,
  extras: ExtraBudgetDto[]
): BudgetYear {
  const months: BudgetMonth[] = config
    ? (monthlyRecords ?? []).map((record) => ({
        month: record.month,
        spent: record.actualSpend,
        accessories: record.accessoriesSpend,
        decoders: record.decodersSpend,
        budget: {
          available: record.available,
          remaining: record.remaining,
          extra: record.extraBudget,
          carriedOver: record.rolloverIn
        }
      }))
    : dashboardSummary.monthlySpending.map(
        ({ month, amount, accessoriesAmount, decodersAmount }) => ({
          month,
          spent: amount,
          accessories: accessoriesAmount,
          decoders: decodersAmount,
          budget: null
        })
      );
  return {
    year,
    currency: config?.currency ?? dashboardSummary.currency,
    config: config ?? null,
    months,
    extras
  };
}

export function spentInYear({ months }: BudgetYear): number {
  return months.reduce((total, { spent }) => total + spent, 0);
}

export function accessoriesInYear({ months }: BudgetYear): number {
  return months.reduce((total, { accessories }) => total + accessories, 0);
}

export function decodersInYear({ months }: BudgetYear): number {
  return months.reduce((total, { decoders }) => total + decoders, 0);
}

/** The whole year against its budget, or null when no budget is set */
export function yearTotal(budgetYear: BudgetYear): BudgetTotal | null {
  if (!budgetYear.config) return null;
  const spent = spentInYear(budgetYear);
  const extra = budgetYear.months.reduce((total, month) => total + (month.budget?.extra ?? 0), 0);
  const budget = budgetYear.config.yearlyAmount + extra;
  return {
    spent,
    accessories: accessoriesInYear(budgetYear),
    decoders: decodersInYear(budgetYear),
    budget,
    remaining: budget - spent
  };
}

export function monthTotal({
  spent,
  accessories,
  decoders,
  budget
}: BudgetMonth): BudgetTotal | null {
  return (
    budget && {
      spent,
      accessories,
      decoders,
      budget: budget.available,
      remaining: budget.remaining
    }
  );
}

/** How much of the bar to fill, from 0 to 100 */
export function share(amount: number, total: number): number {
  if (total <= 0) return amount > 0 ? 100 : 0;
  return Math.min(100, Math.max(0, (amount / total) * 100));
}

/** Month names starting from January, capitalised for labels: many languages write them lowercase */
export function monthNames(locale: string): string[] {
  const formatter = new Intl.DateTimeFormat(locale, { month: 'long' });
  return Array.from({ length: 12 }, (_, month) => {
    const name = formatter.format(new Date(2024, month, 1));
    return name.charAt(0).toLocaleUpperCase(locale) + name.slice(1);
  });
}

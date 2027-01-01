import type {
  BudgetBootstrapDto,
  BudgetConfigDto,
  Currency,
  ExtraBudgetDto
} from '#lib/bindings.ts';

/** Amounts are in cents, like everywhere else */
export interface BudgetMonth {
  /** 1 to 12 */
  month: number;
  /** Models, accessories, decoders, spare parts and publications together */
  spent: number;
  /** The part of `spent` that went on accessories */
  accessories: number;
  /** The part of `spent` that went on decoders */
  decoders: number;
  /** The part of `spent` that went on spare parts */
  spareParts: number;
  /** The part of `spent` that went on publications */
  publications: number;
  /** Null when the year has no budget */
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
  /** The current budget: the one of an older year may have been another */
  config: BudgetConfigDto | null;
  /** Without the extras. Null for a year before the first budget. */
  yearlyBudget: number | null;
  months: BudgetMonth[];
  extras: ExtraBudgetDto[];
  /** Every year with purchases, not only this one */
  spendingYears: number[];
}

export interface BudgetTotal {
  spent: number;
  /** The part of `spent` that went on accessories */
  accessories: number;
  /** The part of `spent` that went on decoders */
  decoders: number;
  /** The part of `spent` that went on spare parts */
  spareParts: number;
  /** The part of `spent` that went on publications */
  publications: number;
  budget: number;
  /** Negative when over budget */
  remaining: number;
}

export function toBudgetYear(
  year: number,
  { config, dashboardSummary, yearlyBudget, monthlyRecords, spendingYears }: BudgetBootstrapDto,
  extras: ExtraBudgetDto[]
): BudgetYear {
  return {
    year,
    currency: config?.currency ?? dashboardSummary.currency,
    config: config ?? null,
    yearlyBudget: yearlyBudget ?? null,
    months: monthlyRecords.map((record) => ({
      month: record.month,
      spent: record.actualSpend,
      accessories: record.accessoriesSpend,
      decoders: record.decodersSpend,
      spareParts: record.sparePartsSpend,
      publications: record.publicationsSpend,
      budget:
        typeof yearlyBudget === 'number'
          ? {
              available: record.available,
              remaining: record.remaining,
              extra: record.extraBudget,
              carriedOver: record.rolloverIn
            }
          : null
    })),
    extras,
    spendingYears
  };
}

const RECENT_YEARS = 6;

/** The years to choose from, newest first */
export interface YearChoices {
  /** This year and the five before it, with or without purchases */
  recent: number[];
  /** The years before those, only if they have purchases */
  older: number[];
}

export function yearChoices(currentYear: number, spendingYears: number[]): YearChoices {
  const recent = Array.from({ length: RECENT_YEARS }, (_, index) => currentYear - index);
  const older = spendingYears.filter((year) => year <= currentYear - RECENT_YEARS);
  return { recent, older: [...new Set(older)].sort((a, b) => b - a) };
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

export function sparePartsInYear({ months }: BudgetYear): number {
  return months.reduce((total, { spareParts }) => total + spareParts, 0);
}

export function publicationsInYear({ months }: BudgetYear): number {
  return months.reduce((total, { publications }) => total + publications, 0);
}

/** The whole year against its budget, or null when it has none */
export function yearTotal(budgetYear: BudgetYear): BudgetTotal | null {
  if (budgetYear.yearlyBudget === null) return null;
  const spent = spentInYear(budgetYear);
  const extra = budgetYear.months.reduce((total, month) => total + (month.budget?.extra ?? 0), 0);
  const budget = budgetYear.yearlyBudget + extra;
  return {
    spent,
    accessories: accessoriesInYear(budgetYear),
    decoders: decodersInYear(budgetYear),
    spareParts: sparePartsInYear(budgetYear),
    publications: publicationsInYear(budgetYear),
    budget,
    remaining: budget - spent
  };
}

export function monthTotal({ budget, ...month }: BudgetMonth): BudgetTotal | null {
  const { spent, accessories, decoders, spareParts, publications } = month;
  return (
    budget && {
      spent,
      accessories,
      decoders,
      spareParts,
      publications,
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

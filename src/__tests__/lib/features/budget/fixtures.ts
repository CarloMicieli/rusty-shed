import type {
  BudgetBootstrapDto,
  BudgetConfigDto,
  ExtraBudgetDto,
  MonthlyBudgetRecordDto
} from '#lib/bindings.ts';

export function makeConfig(overrides: Partial<BudgetConfigDto> = {}): BudgetConfigDto {
  return {
    id: 1,
    mode: 'MONTHLY',
    baseAmount: 10000,
    monthlyAmount: 10000,
    yearlyAmount: 120000,
    currency: 'EUR',
    lastResetYear: 2026,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    version: 1,
    ...overrides
  };
}

export function makeRecord(
  overrides: Partial<MonthlyBudgetRecordDto> = {}
): MonthlyBudgetRecordDto {
  return {
    year: 2026,
    month: 1,
    baseBudget: 10000,
    extraBudget: 0,
    actualSpend: 0,
    accessoriesSpend: 0,
    decodersSpend: 0,
    sparePartsSpend: 0,
    publicationsSpend: 0,
    rolloverIn: 0,
    rolloverOut: 0,
    available: 10000,
    remaining: 10000,
    remainingPercentage: 100,
    status: 'COMPLETED',
    currency: 'EUR',
    ...overrides
  };
}

export function makeExtra(overrides: Partial<ExtraBudgetDto> = {}): ExtraBudgetDto {
  return {
    id: 'extra-1',
    year: 2026,
    month: 2,
    amount: 5000,
    currency: 'EUR',
    reason: 'Birthday gift',
    createdAt: '2026-02-01T00:00:00Z',
    version: 0,
    ...overrides
  };
}

/** Without a budget, only the spending of each month is known */
export function makeBootstrap(
  config: BudgetConfigDto | null,
  records: MonthlyBudgetRecordDto[] = [],
  spending: number[] = Array(12).fill(0),
  accessories: number[] = [],
  decoders: number[] = [],
  spareParts: number[] = [],
  publications: number[] = []
): BudgetBootstrapDto {
  return {
    config,
    dashboardSummary: {
      remainingAmount: null,
      remainingPercentage: null,
      totalAvailable: null,
      currency: 'EUR',
      monthlySpending: spending.map((amount, index) => ({
        month: index + 1,
        amount,
        accessoriesAmount: accessories[index] ?? 0,
        decodersAmount: decoders[index] ?? 0,
        sparePartsAmount: spareParts[index] ?? 0,
        publicationsAmount: publications[index] ?? 0,
        currency: 'EUR'
      })),
      yearlySpending: [],
      monthlyGoal: null,
      quarterlyActivity: []
    },
    monthlyRecords: config ? records : null,
    spendingYears: []
  };
}

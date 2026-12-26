import {
  commands,
  type AddExtraBudgetArgs_Deserialize,
  type SetBudgetConfigArgs_Deserialize
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';
import { toBudgetYear, type BudgetYear } from '../utils/budget-year';

/** The budget and spending of a year. Without a budget, only the current year has its spending. */
export function getBudgetYear(year: number): Promise<SafeResult<BudgetYear>> {
  return safeCmd(async () => {
    const [bootstrap, extras] = await Promise.all([
      commands.getBudgetBootstrap({ year }),
      commands.getExtraBudgets({ year })
    ]);
    return toBudgetYear(year, bootstrap, extras);
  });
}

export function setBudget(args: SetBudgetConfigArgs_Deserialize): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.setBudgetConfig(args));
}

export function addExtraBudget(args: AddExtraBudgetArgs_Deserialize): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.addExtraBudget(args));
}

export function removeExtraBudget(id: string): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.removeExtraBudget({ id }));
}

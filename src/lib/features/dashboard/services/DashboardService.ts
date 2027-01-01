import {
  commands,
  type BudgetDashboardSummary,
  type MaintenanceCardView,
  type OtherItemCounts
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** What is left of the budget, and the spending of this year and the ones before */
export function getBudgetSummary(): Promise<SafeResult<BudgetDashboardSummary>> {
  return safeCmd(() => commands.getBudgetDashboard());
}

/** The publications, track and scenery kits of the user */
export function getOtherItemCounts(): Promise<SafeResult<OtherItemCounts>> {
  return safeCmd(() => commands.getOtherItemCounts());
}

/** The vehicles that need a service */
export function getDueMaintenance(): Promise<SafeResult<MaintenanceCardView[]>> {
  return safeCmd(() => commands.getMaintenanceDashboard());
}

import * as m from '$lib/paraglide/messages.js';
import type { LogLevel } from './log-lines';

const LABELS: Record<LogLevel, () => string> = {
  error: () => m.debug_logs_level_error(),
  warn: () => m.debug_logs_level_warn(),
  info: () => m.debug_logs_level_info(),
  debug: () => m.debug_logs_level_debug(),
  trace: () => m.debug_logs_level_trace(),
  unknown: () => m.debug_logs_level_unknown()
};

/** The translated name of a log level */
export function logLevelLabel(level: LogLevel): string {
  return LABELS[level]();
}

import type { SafeResult } from '#lib/shared/domain/index.ts';
import type { LabelledOption } from '#lib/utils/vehicle-options.ts';

/** How a value is changed. Without one it can only be read. */
export type FieldEdit =
  | {
      kind: 'text';
      value: string;
      /** Shown while editing */
      hint?: string;
      onSave: (value: string) => Promise<void>;
    }
  | {
      kind: 'pick';
      value: string;
      options: LabelledOption[];
      /** How to show an option once chosen, when shorter than in the list */
      display?: (id: string) => string;
      note?: string;
      /** For a long list: puts a search field above it, and says this when nothing matches */
      noResults?: string;
      onSelect: (id: string) => Promise<void>;
    }
  /** Changed in a drawer */
  | { kind: 'open'; onOpen: () => void };

/** Rejects when nothing was saved, which is how a value that is edited in place shows it */
export async function orReject(change: Promise<SafeResult<unknown>>): Promise<void> {
  const result = await change;
  if (!result.ok) throw new Error(result.error.message);
}

export interface Field {
  id: string;
  label: string;
  /** What is shown; null when nothing is recorded */
  value: string | null;
  edit?: FieldEdit;
}

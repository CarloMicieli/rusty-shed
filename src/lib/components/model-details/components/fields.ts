import type { LabelledOption } from '#lib/features/prototypes/utils/vehicle-options.ts';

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
      onSelect: (id: string) => Promise<void>;
    }
  /** Changed in a drawer */
  | { kind: 'open'; onOpen: () => void };

export interface Field {
  id: string;
  label: string;
  /** What is shown; null when nothing is recorded */
  value: string | null;
  edit?: FieldEdit;
}

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ZodType } from 'zod';
import { decoderPurchaseSchema } from '#lib/schemas/decoder-purchase-form.ts';
import { publicationPurchaseSchema } from '#lib/features/publications/schemas/publication-forms.ts';
import { sceneryPurchaseSchema } from '#lib/schemas/scenery-forms.ts';
import { sparePurchaseSchema } from '#lib/schemas/spare-parts-forms.ts';
import { trackPurchaseSchema } from '#lib/schemas/track-purchase-form.ts';

const schemas: [string, ZodType][] = [
  ['decoder', decoderPurchaseSchema],
  ['publication', publicationPurchaseSchema()],
  ['scenery', sceneryPurchaseSchema()],
  ['spare part', sparePurchaseSchema()],
  ['track', trackPurchaseSchema]
];

/** The messages about the date; the other fields are left out */
function dateErrors(schema: ZodType, purchaseDate: string): string[] {
  const issues = schema.safeParse({ purchaseDate }).error?.issues ?? [];
  return issues.filter(({ path }) => path[0] === 'purchaseDate').map(({ message }) => message);
}

describe.each(schemas)('date of a %s purchase', (_, schema) => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(2026, 11, 25, 23, 30));
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('can be today or earlier', () => {
    expect(dateErrors(schema, '2026-12-25')).toEqual([]);
    expect(dateErrors(schema, '2020-01-31')).toEqual([]);
  });

  it('cannot be in the future', () => {
    expect(dateErrors(schema, '2026-12-26')).toEqual(['The date cannot be in the future']);
  });
});

import { describe, expect, it } from 'vitest';
import { wishlistFormSchema } from '#lib/schemas/wishlist-form.ts';
import * as m from '#lib/paraglide/messages.js';

function issues(overrides: Record<string, unknown>) {
  const result = wishlistFormSchema.safeParse({
    wishlistId: 'trn:wishlist:1',
    manufacturerId: 'trn:manufacturer:acme',
    productCode: '60100',
    description: 'E 656',
    category: 'LOCOMOTIVES',
    scale: 'H0',
    powerMethod: 'DC',
    epoch: 'IV',
    ...overrides
  });
  return result.success
    ? []
    : result.error.issues.map(({ path, message }) => ({ path: path.join('.'), message }));
}

describe('wishlistFormSchema', () => {
  it('accepts a model with all the required fields', () => {
    expect(issues({})).toEqual([]);
  });

  it.each([null, undefined])('refuses a model whose category is %s', (category) => {
    expect(issues({ category })).toEqual([
      { path: 'category', message: m.add_model_validation_category() }
    ]);
  });

  it.each([null, '', ' '])('refuses a model whose epoch is %j', (epoch) => {
    expect(issues({ epoch })).toEqual([{ path: 'epoch', message: m.add_model_validation_epoch() }]);
  });
});

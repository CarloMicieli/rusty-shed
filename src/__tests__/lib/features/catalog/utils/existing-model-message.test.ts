import { describe, expect, it } from 'vitest';
import { existingModelMessage } from '#lib/features/catalog/utils/existing-model-message.ts';

describe('existingModelMessage', () => {
  it('says that nothing was saved when nothing was missing', () => {
    expect(existingModelMessage('60100', { filledDetails: [] })).toBe(
      '60100 is already in the catalogue. The stored model was added unchanged: the model details you entered were not saved.'
    );
  });

  it('lists every filled in detail, and says that the others were not saved', () => {
    const message = existingModelMessage('60100', {
      filledDetails: [
        'description',
        'details',
        'deliveryDate',
        'availabilityStatus',
        'rollingStocks'
      ]
    });

    expect(message).toContain(
      'Description, Details, Delivery Date, Availability Status, Rolling Stocks.'
    );
    expect(message).toContain('the other details you entered were not saved');
  });
});

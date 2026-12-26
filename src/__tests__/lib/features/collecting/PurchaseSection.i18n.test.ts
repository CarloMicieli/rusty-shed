import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { baseLocale, overwriteGetLocale } from '#lib/paraglide/runtime.js';
import PurchaseSection from '#lib/features/collecting/components/PurchaseSection.svelte';
import type { PurchaseFormState } from '#lib/features/collecting/types/AddModelFormTypes.ts';

const purchase: PurchaseFormState = {
  sellerId: null,
  priceAmount: null,
  priceCurrency: 'EUR',
  purchaseCondition: null,
  modelCondition: null,
  boxCondition: null,
  notes: '',
  purchaseDate: '',
  purchaseType: 'STANDARD',
  depositAmount: null,
  depositCurrency: null,
  preorderTotalAmount: null,
  preorderTotalCurrency: null,
  expectedDate: null
};

function setup(values: Partial<PurchaseFormState> = {}, dark = true) {
  return render(PurchaseSection, {
    purchase: { ...purchase, ...values },
    sellers: [],
    expanded: true,
    onToggle: vi.fn(),
    dark
  });
}

describe('PurchaseSection in Italian', () => {
  beforeEach(() => overwriteGetLocale(() => 'it'));

  afterEach(() => {
    cleanup();
    overwriteGetLocale(() => baseLocale);
  });

  it.each([
    ['STANDARD', true, 7],
    ['STANDARD', false, 7],
    ['PREORDER', true, 7],
    ['PREORDER', false, 7]
  ] as const)('marks the optional fields (%s, dark %s)', (purchaseType, dark, count) => {
    const { container } = setup({ purchaseType }, dark);
    expect(container.textContent).not.toContain('(optional)');
    expect(container.textContent?.match(/\(facoltativo\)/g)).toHaveLength(count);
    expect(container.textContent).not.toContain('Select date');
  });

  it('lists the conditions', async () => {
    setup();
    const lists = {
      'Condizione di Acquisto (facoltativo)': ['Nuovo', 'Usato'],
      'Condizione Modello (facoltativo)': [
        'Perfetto',
        'Quasi perfetto',
        'Ottimo',
        'Molto buono',
        'Buono',
        'Discreto',
        'Scarso',
        'Solo per ricambi'
      ],
      'Condizione Scatola (facoltativo)': [
        'Originale – perfetta',
        'Originale – buona',
        'Originale – usurata',
        'Scatola sostitutiva',
        'Senza scatola'
      ]
    };
    const user = userEvent.setup({ pointerEventsCheck: 0 });
    for (const [label, options] of Object.entries(lists)) {
      screen.getByLabelText(label).focus();
      await user.keyboard('{Enter}');
      const items = await screen.findAllByRole('option');
      expect(items.map((item) => item.textContent?.trim())).toEqual(options);
      await user.keyboard('{Escape}');
      await vi.waitFor(() => expect(screen.queryByRole('option')).not.toBeInTheDocument());
    }
  });

  it('shows the stored values with their translation', () => {
    setup({ purchaseCondition: 'PRE_OWNED', modelCondition: 'NEAR_MINT', boxCondition: 'NO_BOX' });
    expect(screen.getByLabelText(/Condizione di Acquisto/)).toHaveTextContent('Usato');
    expect(screen.getByLabelText(/Condizione Modello/)).toHaveTextContent('Quasi perfetto');
    expect(screen.getByLabelText(/Condizione Scatola/)).toHaveTextContent('Senza scatola');
  });
});

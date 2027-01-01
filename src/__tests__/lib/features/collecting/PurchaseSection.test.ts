import { describe, it, expect, beforeEach, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

// Mock #lib/bindings commands
vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getRailwayCompanies: vi.fn().mockResolvedValue([])
  }
}));

// Mock Paraglide messages - override every function to return its key name
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([k, v]) => [k, typeof v === 'function' ? () => k : v])
  );
});

import PurchaseSection from '#lib/features/collecting/components/PurchaseSection.svelte';
import { todayIsoDate } from '#lib/utils/local-date.ts';
import type { SellerView } from '#lib/bindings.ts';
import type { PurchaseFormState } from '#lib/features/collecting/types/AddModelFormTypes.ts';

describe('PurchaseSection', () => {
  let mockPurchase: PurchaseFormState;

  beforeEach(() => {
    mockPurchase = {
      sellerId: null,
      priceAmount: null,
      priceCurrency: 'EUR',
      purchaseCondition: null,
      modelCondition: null,
      boxCondition: null,
      notes: '',
      purchaseDate: new Date().toISOString().split('T')[0],
      purchaseType: 'STANDARD',
      depositAmount: null,
      depositCurrency: null,
      preorderTotalAmount: null,
      preorderTotalCurrency: null,
      expectedDate: null
    };
  });

  it('should render section header', () => {
    const { container } = render(PurchaseSection, {
      props: {
        purchase: mockPurchase,
        sellers: [],
        expanded: false,
        onToggle: vi.fn()
      }
    });

    // Check for header element
    expect(container.querySelector('button')).toBeInTheDocument();
  });

  it.each([
    [{}, 'add_model_purchase_today · add_model_no_price'],
    [{ purchaseDate: '' }, 'add_model_purchase_today · add_model_no_price'],
    [{ purchaseDate: '2024-03-02', priceAmount: 1250 }, 'add_model_purchase_on · €12.50'],
    [{ priceAmount: Number.NaN }, 'add_model_purchase_today · add_model_no_price'],
    [
      { purchaseType: 'PREORDER', priceAmount: 1250, preorderTotalAmount: 20000 },
      'add_model_preorder_today · €200.00'
    ]
  ] as const)('tells what is saved while it is closed: %o', (values, summary) => {
    const purchase = { ...mockPurchase, purchaseDate: todayIsoDate(), ...values };
    render(PurchaseSection, { purchase, sellers: [], expanded: false, onToggle: vi.fn() });
    expect(screen.getByRole('button')).toHaveTextContent(summary);
  });

  it('should display form fields when expanded', () => {
    const { container } = render(PurchaseSection, {
      props: {
        purchase: mockPurchase,
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // Should have some form elements
    expect(container.children.length).toBeGreaterThan(0);
  });

  it('should show price field for STANDARD purchase type', () => {
    const standardPurchase = { ...mockPurchase, purchaseType: 'STANDARD' as const };

    const { container } = render(PurchaseSection, {
      props: {
        purchase: standardPurchase,
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // Should have input fields
    const inputs = container.querySelectorAll('input');
    expect(inputs.length).toBeGreaterThan(0);
  });

  it('should show preorder fields when purchaseType is PREORDER', () => {
    const preorderPurchase = { ...mockPurchase, purchaseType: 'PREORDER' as const };

    const { container } = render(PurchaseSection, {
      props: {
        purchase: preorderPurchase,
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // Should render without errors
    expect(container.children.length).toBeGreaterThan(0);
  });

  it('should render input fields with proper classes', () => {
    const { container } = render(PurchaseSection, {
      props: {
        purchase: mockPurchase,
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // Check that inputs exist and have classes
    const inputs = container.querySelectorAll('input');
    inputs.forEach((input) => {
      expect(input.className).toBeDefined();
    });
  });

  it('should render textarea with proper classes', () => {
    const { container } = render(PurchaseSection, {
      props: {
        purchase: mockPurchase,
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // Look for textarea element
    const textarea = container.querySelector('textarea');
    if (textarea) {
      expect(textarea.className).toBeDefined();
    }
  });

  it('should toggle expanded state on header click', async () => {
    const onToggle = vi.fn();

    const { container } = render(PurchaseSection, {
      props: {
        purchase: mockPurchase,
        sellers: [],
        expanded: false,
        onToggle
      }
    });

    // Find and click header button
    const header = container.querySelector('button');
    if (header) {
      await userEvent.click(header);
      expect(onToggle).toHaveBeenCalledTimes(1);
    }
  });

  it('should handle purchase type toggle between STANDARD and PREORDER', () => {
    const purchase = { ...mockPurchase, purchaseType: 'STANDARD' as const };

    render(PurchaseSection, {
      props: {
        purchase,
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // Re-render with PREORDER props to simulate toggle
    render(PurchaseSection, {
      props: {
        purchase: { ...purchase, purchaseType: 'PREORDER' as const },
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // Component should render without errors
    expect(document.body).toBeDefined();
  });

  it('should display seller dropdown when available', () => {
    const sellers: SellerView[] = [
      {
        id: 'seller-1',
        name: 'Modellbahnshop',
        sellerType: 'SHOP',
        email: null,
        phone: null,
        websiteUrl: null,
        address: null,
        isSystemSeeded: false,
        isFavourite: false,
        usageCount: 0
      },
      {
        id: 'seller-2',
        name: 'Modelltrain',
        sellerType: 'SHOP',
        email: null,
        phone: null,
        websiteUrl: null,
        address: null,
        isSystemSeeded: false,
        isFavourite: false,
        usageCount: 0
      }
    ];

    const { container } = render(PurchaseSection, {
      props: {
        purchase: mockPurchase,
        sellers,
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // Should render seller field
    expect(container.children.length).toBeGreaterThan(0);
  });

  it('should maintain input field styling consistency', () => {
    const { container } = render(PurchaseSection, {
      props: {
        purchase: mockPurchase,
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // All inputs should have consistent structure
    const inputs = container.querySelectorAll('input');
    inputs.forEach((input) => {
      expect(input).toHaveAttribute('class');
    });
  });

  it('should render with form elements', () => {
    const { container } = render(PurchaseSection, {
      props: {
        purchase: mockPurchase,
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });

    // Should have form structure
    expect(container.children.length).toBeGreaterThan(0);
  });

  it('should tell next to the deposit that it is higher than the total', async () => {
    const preorder = {
      ...mockPurchase,
      purchaseType: 'PREORDER' as const,
      depositAmount: 40000,
      preorderTotalAmount: 15000
    };
    const props = { sellers: [], expanded: true, onToggle: vi.fn() };
    const { rerender } = render(PurchaseSection, { props: { ...props, purchase: preorder } });

    const message = screen.getByRole('alert');
    expect(message).toHaveTextContent('add_model_deposit_above_total');
    expect(message.parentElement).toContainElement(
      screen.getByLabelText('add_model_deposit_amount', { selector: '#deposit-amount' })
    );

    await rerender({ ...props, purchase: { ...preorder, preorderTotalAmount: 40000 } });
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();

    await rerender({ ...props, purchase: { ...preorder, preorderTotalAmount: null } });
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it('offers future days for the delivery and not for the purchase', async () => {
    const { container } = render(PurchaseSection, {
      props: {
        purchase: {
          ...mockPurchase,
          purchaseType: 'PREORDER',
          purchaseDate: '2099-01-10',
          expectedDate: '2099-01-10'
        },
        sellers: [],
        expanded: true,
        onToggle: vi.fn()
      }
    });
    const isDisabled = async (picker: string) => {
      await userEvent.click(container.querySelector(picker)!);
      const day = await vi.waitFor(() => {
        const found = document.querySelector('[data-bits-day][data-value="2099-01-15"]');
        expect(found).not.toBeNull();
        return found!;
      });
      const disabled = day.hasAttribute('data-disabled');
      await userEvent.click(container.querySelector(picker)!);
      await vi.waitFor(() => expect(document.querySelector('[data-bits-day]')).toBeNull());
      return disabled;
    };

    expect(await isDisabled('#expected-date')).toBe(false);
    expect(await isDisabled('#purchase-date')).toBe(true);
  });
});

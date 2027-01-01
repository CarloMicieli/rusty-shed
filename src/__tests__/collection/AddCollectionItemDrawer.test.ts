import { describe, it, expect, vi, beforeEach } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { get, writable, type Writable } from 'svelte/store';

type FormState = {
  manufacturerId: string | null;
  productCode: string;
  description: string;
  category: string | null;
  scale: string | null;
  powerMethod: string | null;
  epoch: string | null;
  rollingStocks: Array<{
    uid: string;
    prototypeId: string | null;
    roadNumber: string;
  }>;
  purchase: {
    sellerId: string | null;
    priceAmount: number | null;
    priceCurrency: string;
    purchaseCondition: string | null;
    modelCondition: string | null;
    boxCondition: string | null;
    notes: string;
    purchaseDate: string;
    purchaseType: 'STANDARD' | 'PREORDER';
    depositAmount: number | null;
    depositCurrency: string | null;
    preorderTotalAmount: number | null;
    preorderTotalCurrency: string | null;
    expectedDate: string | null;
  };
};

const mockCommands = vi.hoisted(() => ({
  getManufacturers: vi.fn().mockResolvedValue([{ id: 'mfg-1', name: 'Roco' }]),
  getPrototypes: vi.fn().mockResolvedValue([]),
  getLiveries: vi.fn().mockResolvedValue([]),
  getSellers: vi.fn().mockResolvedValue([{ id: 'seller-1', name: 'Model Shop' }])
}));

const mockCollectionState = vi.hoisted(() => ({
  addRailwayModel: vi.fn().mockResolvedValue({
    ok: true,
    data: { modelAlreadyExisted: false, filledDetails: [] }
  })
}));

const mockToaster = vi.hoisted(() => ({
  success: vi.fn(),
  error: vi.fn(),
  info: vi.fn(),
  warning: vi.fn(),
  loading: vi.fn(),
  promise: vi.fn(),
  custom: vi.fn(),
  message: vi.fn(),
  dismiss: vi.fn()
}));

const mockSuperFormState = vi.hoisted(() => {
  let latestFormStore: Writable<FormState> | null = null;

  return {
    createStore(initial: FormState) {
      latestFormStore = writable(structuredClone(initial));
      return latestFormStore;
    },
    resetStore(next: FormState) {
      if (!latestFormStore) return;
      latestFormStore.set(structuredClone(next));
    },
    snapshot() {
      if (!latestFormStore) {
        throw new Error('superForm store not initialized');
      }
      return get(latestFormStore);
    },
    reset() {
      latestFormStore = null;
    }
  };
});

vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([key, value]) => [
      key,
      typeof value === 'function' ? () => key : value
    ])
  );
});

vi.mock('sveltekit-superforms/adapters', () => ({
  zod4: vi.fn((schema: unknown) => schema)
}));

vi.mock('sveltekit-superforms', () => ({
  defaults: vi.fn((initial: unknown) => initial),
  superForm: vi.fn(
    (
      initial: FormState,
      options: {
        onUpdate?: (ctx: {
          form: { valid: boolean; data: FormState; errors: object };
          cancel: () => void;
        }) => Promise<void> | void;
      }
    ) => {
      const form = mockSuperFormState.createStore(initial);
      const errors = writable<Record<string, unknown>>({});
      const tainted = writable(false);

      const enhance = (node: HTMLFormElement) => {
        const onSubmit = async (event: Event) => {
          event.preventDefault();
          await options.onUpdate?.({
            form: { valid: true, data: get(form), errors: {} },
            cancel: () => {}
          });
        };

        node.addEventListener('submit', onSubmit);
        return {
          destroy() {
            node.removeEventListener('submit', onSubmit);
          }
        };
      };

      return {
        form,
        errors,
        tainted,
        enhance,
        reset: ({ data }: { data: FormState }) => {
          mockSuperFormState.resetStore(data);
        },
        isTainted: () => false
      };
    }
  )
}));

vi.mock('#lib/bindings.ts', () => ({
  commands: mockCommands
}));

vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => mockCollectionState
}));

vi.mock('#lib/state/settings.svelte.ts', () => ({
  settingsState: { settings: { currency: 'EUR' } }
}));

vi.mock('#lib/toaster.ts', () => ({
  toaster: mockToaster
}));

vi.mock('#lib/features/collecting/components/ModelSearchSection.svelte', async () => {
  const mod = await import('./ModelSearchSection.mock.svelte');
  return { default: mod.default };
});

vi.mock('#lib/features/quick-add/QuickAddDrawer.svelte', async () => {
  const mod = await import('../stubs/QuickAddDrawerStub.svelte');
  return { default: mod.default };
});

import AddCollectionItemDrawer from '#lib/features/collecting/components/AddCollectionItemDrawer.svelte';
import { commands } from '#lib/bindings.ts';

describe('AddCollectionItemDrawer', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    mockSuperFormState.reset();
  });

  it('loads reference data when drawer opens', async () => {
    const onClose = vi.fn();
    const onSuccess = vi.fn();

    const { rerender } = render(AddCollectionItemDrawer, {
      props: { open: false, onClose, onSuccess }
    });

    expect(commands.getManufacturers).not.toHaveBeenCalled();
    expect(commands.getPrototypes).not.toHaveBeenCalled();
    expect(commands.getSellers).not.toHaveBeenCalled();

    await rerender({ open: true, onClose, onSuccess });

    await waitFor(() => {
      expect(commands.getManufacturers).toHaveBeenCalledOnce();
      expect(commands.getPrototypes).toHaveBeenCalledOnce();
      expect(commands.getSellers).toHaveBeenCalledOnce();
      expect(screen.getByTestId('loading-state')).toHaveTextContent('ready');
    });
  });

  it('offers to try again when the reference data cannot be loaded', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    mockCommands.getSellers.mockRejectedValueOnce(new Error('locked'));
    render(AddCollectionItemDrawer, {
      props: { open: true, onClose: vi.fn(), onSuccess: vi.fn() }
    });

    expect(await screen.findByText('scenery_error_load_form')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'add_model_submit' })).toBeDisabled();
    await userEvent.setup().click(screen.getByRole('button', { name: 'maintenance_error_retry' }));

    await waitFor(() => expect(screen.getByTestId('loading-state')).toHaveTextContent('ready'));
    expect(screen.queryByText('scenery_error_load_form')).not.toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'add_model_submit' })).toBeEnabled();
  });

  it('adds and removes rolling stock entries through callbacks', async () => {
    const user = userEvent.setup();
    render(AddCollectionItemDrawer, {
      props: {
        open: true,
        onClose: vi.fn(),
        onSuccess: vi.fn()
      }
    });

    await waitFor(() => {
      expect(screen.getByTestId('rolling-stock-count')).toHaveTextContent('0');
    });

    await user.click(screen.getByRole('button', { name: 'add-rolling-stock' }));
    await waitFor(() => {
      expect(screen.getByTestId('rolling-stock-count')).toHaveTextContent('1');
    });

    await user.click(screen.getByRole('button', { name: 'remove-rolling-stock' }));
    await waitFor(() => {
      expect(screen.getByTestId('rolling-stock-count')).toHaveTextContent('0');
    });
  });

  it('maps form data and submits successfully', async () => {
    const user = userEvent.setup();
    const onSuccess = vi.fn();

    render(AddCollectionItemDrawer, {
      props: {
        open: true,
        onClose: vi.fn(),
        onSuccess
      }
    });

    await user.click(screen.getByRole('button', { name: 'prepare-valid-form' }));
    await user.click(screen.getByRole('button', { name: 'add_model_submit' }));

    await waitFor(() => {
      expect(mockCollectionState.addRailwayModel).toHaveBeenCalledOnce();
      expect(onSuccess).toHaveBeenCalledOnce();
    });

    expect(mockCollectionState.addRailwayModel).toHaveBeenCalledWith(
      expect.objectContaining({
        railwayModel: expect.objectContaining({
          manufacturerId: 'mfg-1',
          productCode: 'HR2906',
          description: { en: 'Electric Locomotive', it: null, de: null, fr: null },
          category: 'LOCOMOTIVE',
          scale: 'H0',
          epoch: 'IV',
          powerMethod: 'DC',
          rollingStocks: [
            expect.objectContaining({
              prototype: { kind: 'existing', id: 'trn:prototype:fs-e656' },
              livery: null,
              roadNumber: '656 001'
            })
          ]
        }),
        priceAmount: 25999,
        priceCurrency: 'EUR',
        sellerId: 'seller-1',
        purchaseType: 'PREORDER',
        depositAmount: 5000,
        depositCurrency: 'EUR',
        preorderTotalAmount: 25999,
        preorderTotalCurrency: 'EUR',
        expectedDate: '2026-12-01'
      })
    );
  });

  it('does not take the hidden price for the total of a pre-order', async () => {
    const user = userEvent.setup();
    render(AddCollectionItemDrawer, {
      props: { open: true, onClose: vi.fn(), onSuccess: vi.fn() }
    });

    await user.click(screen.getByRole('button', { name: 'prepare-valid-form' }));
    await user.click(screen.getByRole('button', { name: 'clear-preorder-total' }));
    await user.click(screen.getByRole('button', { name: 'add_model_submit' }));

    await waitFor(() => {
      expect(mockCollectionState.addRailwayModel).toHaveBeenCalledWith(
        expect.objectContaining({ priceAmount: 25999, preorderTotalAmount: 0 })
      );
    });
  });

  it('keeps drawer open and does not call onSuccess when submit fails', async () => {
    const user = userEvent.setup();
    const onSuccess = vi.fn();
    mockCollectionState.addRailwayModel.mockResolvedValueOnce({
      ok: false,
      error: { kind: 'database', message: 'save failed', retryable: true }
    });

    render(AddCollectionItemDrawer, {
      props: {
        open: true,
        onClose: vi.fn(),
        onSuccess
      }
    });

    await user.click(screen.getByRole('button', { name: 'prepare-valid-form' }));
    await user.click(screen.getByRole('button', { name: 'add_model_submit' }));

    await waitFor(() => {
      expect(mockCollectionState.addRailwayModel).toHaveBeenCalledOnce();
      // Above the footer, for as long as the drawer is open
      expect(screen.getByRole('alert')).toHaveTextContent('error_toast_database');
    });
    expect(onSuccess).not.toHaveBeenCalled();
  });

  it('quick-add manufacturer updates submit payload manufacturerId', async () => {
    const user = userEvent.setup();
    render(AddCollectionItemDrawer, {
      props: {
        open: true,
        onClose: vi.fn(),
        onSuccess: vi.fn()
      }
    });

    await user.click(screen.getByRole('button', { name: 'open-quick-add-manufacturer' }));
    await user.click(screen.getByRole('button', { name: 'quick-form-success' }));

    await user.click(screen.getByRole('button', { name: 'prepare-valid-form' }));
    await user.click(screen.getByRole('button', { name: 'add_model_submit' }));

    await waitFor(() => {
      expect(mockCollectionState.addRailwayModel).toHaveBeenCalled();
    });

    const lastCallArgs = mockCollectionState.addRailwayModel.mock.calls.at(-1)?.[0];
    expect(lastCallArgs).toEqual(
      expect.objectContaining({
        railwayModel: expect.objectContaining({
          manufacturerId: 'trn:manufacturer:new-maker'
        })
      })
    );
    expect(mockToaster.success).toHaveBeenCalledWith('quick_add_manufacturer_success');
  });

  it('quick-add seller updates submit payload sellerId', async () => {
    const user = userEvent.setup();
    render(AddCollectionItemDrawer, {
      props: {
        open: true,
        onClose: vi.fn(),
        onSuccess: vi.fn()
      }
    });

    await user.click(screen.getByRole('button', { name: 'open-quick-add-seller' }));
    await user.click(screen.getByRole('button', { name: 'quick-form-success' }));

    await user.click(screen.getByRole('button', { name: 'prepare-valid-form' }));
    await user.click(screen.getByRole('button', { name: 'add_model_submit' }));

    await waitFor(() => {
      expect(mockCollectionState.addRailwayModel).toHaveBeenCalled();
    });

    const lastCallArgs = mockCollectionState.addRailwayModel.mock.calls.at(-1)?.[0];
    expect(lastCallArgs).toEqual(
      expect.objectContaining({
        sellerId: 'trn:seller:new-party'
      })
    );
    expect(mockToaster.success).toHaveBeenCalledWith('quick_add_seller_success');
  });
});

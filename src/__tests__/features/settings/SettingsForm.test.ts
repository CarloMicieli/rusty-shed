import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, screen, waitFor } from '@testing-library/svelte';
import { get, writable, type Writable } from 'svelte/store';
import SettingsForm from '#lib/components/SettingsForm.svelte';
import { DEFAULT_CATALOGUE_BASE_URL } from '#lib/bindings.ts';
import type { UpdateSettingsInput_Deserialize, UserSettings_Serialize } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

type FormShape = UpdateSettingsInput_Deserialize;

const mockSuperFormState = vi.hoisted(() => {
  let latestFormStore: Writable<FormShape> | null = null;
  let currentValid = true;
  let currentErrors: Partial<Record<keyof FormShape, string>> = {};
  let currentTainted: boolean | Record<string, boolean> = false;

  return {
    setValid(value: boolean) {
      currentValid = value;
    },
    setErrors(value: Partial<Record<keyof FormShape, string>>) {
      currentErrors = value;
    },
    setTainted(value: boolean | Record<string, boolean>) {
      currentTainted = value;
    },
    updateForm(updater: (value: FormShape) => FormShape) {
      if (!latestFormStore) throw new Error('superForm store not initialized');
      latestFormStore.update((current) => updater(current));
    },
    createStore(initial: FormShape) {
      latestFormStore = writable({ ...initial });
      return latestFormStore;
    },
    getSnapshot() {
      if (!latestFormStore) throw new Error('superForm store not initialized');
      return get(latestFormStore);
    },
    getValid() {
      return currentValid;
    },
    getErrors() {
      return currentErrors;
    },
    getTainted() {
      return currentTainted;
    },
    reset() {
      latestFormStore = null;
      currentValid = true;
      currentErrors = {};
      currentTainted = false;
    }
  };
});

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
  superForm: vi.fn(
    (
      initial: FormShape,
      options: {
        onUpdate?: (ctx: {
          form: { valid: boolean; data: FormShape; errors: unknown };
          cancel: () => void;
        }) => Promise<void> | void;
      }
    ) => {
      const form = mockSuperFormState.createStore(initial);
      const tainted = writable(mockSuperFormState.getTainted());
      const errors = writable(mockSuperFormState.getErrors());

      const enhance = (node: HTMLFormElement) => {
        const onSubmit = async (event: Event) => {
          event.preventDefault();
          tainted.set(mockSuperFormState.getTainted());
          errors.set(mockSuperFormState.getErrors());
          await options.onUpdate?.({
            form: {
              valid: mockSuperFormState.getValid(),
              data: get(form),
              errors: mockSuperFormState.getErrors()
            },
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

      const isTainted = (value: boolean | Record<string, boolean>) =>
        typeof value === 'boolean' ? value : Object.keys(value).length > 0;

      return { form, tainted, errors, enhance, isTainted, reset: vi.fn() };
    }
  )
}));

vi.mock('#lib/components/ui/select/index.ts', () => ({
  Root: function SelectRoot() {},
  Trigger: function SelectTrigger() {},
  Content: function SelectContent() {},
  Item: function SelectItem() {}
}));

const baseSettings: UserSettings_Serialize = {
  currency: 'EUR',
  measureUnit: 'Metric',
  favouriteScale: 'H0',
  powerMethod: 'DC',
  language: 'en',
  theme: 'steampunk-dark',
  has_completed_onboarding: false,
  catalogueBaseUrl: 'https://example.com/models',
  developerMode: false
};

describe('SettingsForm.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockSuperFormState.reset();
  });

  it('renders with provided settings and default save state', () => {
    const onsubmit = vi.fn();
    render(SettingsForm, { settings: baseSettings, onsubmit });

    expect(screen.getByText(m.settings_title())).toBeInTheDocument();
    expect(screen.getByText(m.settings_subtitle())).toBeInTheDocument();
    expect(screen.getByRole('button', { name: m.save_button() })).toBeEnabled();
    expect(screen.queryByText(m.settings_saving_button())).not.toBeInTheDocument();
  });

  it('calls onsubmit with latest form data when form update is valid', async () => {
    const onsubmit = vi.fn();
    render(SettingsForm, { settings: baseSettings, onsubmit });

    mockSuperFormState.setTainted({ currency: true });
    mockSuperFormState.updateForm((current) => ({ ...current, currency: 'USD' }));

    await fireEvent.click(screen.getByRole('button', { name: m.save_button() }));

    await waitFor(() => {
      expect(onsubmit).toHaveBeenCalledTimes(1);
      expect(onsubmit).toHaveBeenCalledWith({
        measureUnit: 'Metric',
        favouriteScale: 'H0',
        powerMethod: 'DC',
        language: 'en',
        theme: 'steampunk-dark',
        catalogueBaseUrl: 'https://example.com/models',
        developerMode: false,
        currency: 'USD'
      });
    });
  });

  it('does not call onsubmit when superform reports invalid update', async () => {
    const onsubmit = vi.fn();
    mockSuperFormState.setValid(false);
    mockSuperFormState.setErrors({ currency: 'errors_currency_required' });

    render(SettingsForm, { settings: baseSettings, onsubmit });

    await fireEvent.click(screen.getByRole('button', { name: m.save_button() }));

    await waitFor(() => {
      expect(onsubmit).not.toHaveBeenCalled();
    });
  });

  it('keeps the currency while there are purchases', async () => {
    const onconvert = vi.fn();
    const props = { settings: baseSettings, onsubmit: vi.fn(), onconvert };
    const { rerender } = render(SettingsForm, {
      ...props,
      currencyStatus: { purchaseCount: 0, unconvertedCount: 0 }
    });
    expect(screen.queryByText(m.settings_currency_locked({ currency: 'EUR' }))).toBeNull();

    await rerender({ currencyStatus: { purchaseCount: 3, unconvertedCount: 0 } });
    expect(screen.getByText(m.settings_currency_locked({ currency: 'EUR' }))).toBeInTheDocument();
    const convert = m.settings_currency_convert({ currency: 'EUR' });
    expect(screen.queryByRole('button', { name: convert })).toBeNull();

    await rerender({ currencyStatus: { purchaseCount: 3, unconvertedCount: 2 } });
    await fireEvent.click(screen.getByRole('button', { name: convert }));
    expect(onconvert).toHaveBeenCalledOnce();
  });

  it('restores the default address of the catalogue', async () => {
    render(SettingsForm, { settings: baseSettings, onsubmit: vi.fn() });
    expect(screen.getByRole('textbox', { name: m.settings_catalogue_url_label() })).toHaveValue(
      'https://example.com/models'
    );

    const restore = screen.getByRole('button', { name: m.settings_catalogue_restore() });
    await fireEvent.click(restore);

    expect(mockSuperFormState.getSnapshot().catalogueBaseUrl).toBe(DEFAULT_CATALOGUE_BASE_URL);
    expect(restore).toBeDisabled();
  });

  it('turns the developer mode on', async () => {
    render(SettingsForm, { settings: baseSettings, onsubmit: vi.fn() });
    const developerMode = screen.getByRole('checkbox', {
      name: m.settings_developer_mode_label()
    });
    expect(developerMode).not.toBeChecked();
    expect(developerMode).toHaveAccessibleDescription(m.settings_developer_mode_hint());

    await fireEvent.click(developerMode);
    expect(mockSuperFormState.getSnapshot().developerMode).toBe(true);
  });

  it('shows what is wrong with the address of the catalogue', () => {
    mockSuperFormState.setErrors({ catalogueBaseUrl: 'invalid address' });
    render(SettingsForm, { settings: baseSettings, onsubmit: vi.fn() });

    expect(screen.getByText('invalid address')).toBeInTheDocument();
    expect(screen.getByRole('textbox', { name: m.settings_catalogue_url_label() })).toBeInvalid();
  });

  it('shows saving state and disables submit button when saving is true', () => {
    const onsubmit = vi.fn();
    render(SettingsForm, { settings: baseSettings, onsubmit, saving: true });

    expect(screen.getByRole('button', { name: m.settings_saving_button() })).toBeDisabled();
    expect(screen.queryByRole('button', { name: m.save_button() })).not.toBeInTheDocument();
  });
});

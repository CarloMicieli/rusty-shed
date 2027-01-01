import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import type { ComponentProps } from 'svelte';

vi.mock('#lib/paraglide/messages.js', () => ({
  searchable_select_search_placeholder: () => 'Search...',
  form_new_model_select_placeholder: () => 'Select...',
  app_search_no_results: () => 'No results',
  quick_add_entity_manufacturer: () => 'manufacturer',
  quick_add_entity_seller: () => 'seller',
  quick_add_entity_buyer: () => 'buyer',
  quick_add_duplicate_warning: ({ entity }: { entity: string }) =>
    `A ${entity} with this name already exists.`,
  quick_add_name_conflict: ({ entity }: { entity: string }) =>
    `A ${entity} with a very similar name already exists.`,
  quick_add_save_failed: () => 'Could not save. Please try again.',
  quick_add_name_required: () => 'Name is required.',
  quick_add_name_symbols_only: () => 'The name needs a letter or digit.',
  quick_add_field_name: () => 'Name',
  quick_add_name_placeholder: () => 'Enter name',
  quick_add_field_website: () => 'Website',
  quick_add_website_placeholder: () => 'https://example.com',
  quick_add_field_country: () => 'Country',
  quick_add_country_none: () => 'No country',
  quick_add_country_unknown: () => 'Unknown country.',
  seller_form_validation_website_invalid: () => 'Invalid URL',
  quick_add_drawer_title_manufacturer: () => 'Add manufacturer',
  quick_add_drawer_title_seller: () => 'Add seller',
  common_cancel: () => 'Cancel',
  common_save: () => 'Save',
  action_close: () => 'Close',
  drawer_discard_title: () => 'Discard changes?',
  drawer_discard_description: () => 'You have unsaved changes.',
  drawer_discard_confirm: () => 'Discard',
  drawer_discard_cancel: () => 'Keep editing'
}));

const createManufacturer = vi.fn();
const createSeller = vi.fn();

vi.mock('#lib/bindings.ts', () => ({
  commands: {
    createManufacturer: (...args: unknown[]) => createManufacturer(...args),
    createSeller: (...args: unknown[]) => createSeller(...args)
  }
}));

import QuickAddDrawer from '#lib/features/quick-add/QuickAddDrawer.svelte';
import { normalizeError } from '#lib/shared/services/index.ts';

describe('QuickAddDrawer', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('refuses the name of an existing manufacturer, whatever its case', async () => {
    const user = userEvent.setup();
    render(QuickAddDrawer, {
      props: {
        target: 'manufacturer',
        existingNames: ['ACME'],
        onSuccess: vi.fn(),
        onClose: vi.fn()
      }
    });

    await user.type(screen.getByLabelText('Name *'), 'acme');

    expect(screen.getByText('A manufacturer with this name already exists.')).toBeInTheDocument();
    expect(screen.getByLabelText('Name *')).toBeInvalid();
    await user.click(screen.getByRole('button', { name: 'Save' }));
    expect(createManufacturer).not.toHaveBeenCalled();
  });

  it('starts from the name, and tells that it is missing', async () => {
    const user = userEvent.setup();
    render(QuickAddDrawer, {
      props: { target: 'seller', existingNames: [], onSuccess: vi.fn(), onClose: vi.fn() }
    });
    await vi.waitFor(() => expect(screen.getByLabelText('Name *')).toHaveFocus());

    await user.click(screen.getByRole('button', { name: 'Save' }));
    expect(screen.getByLabelText('Name *')).toHaveAccessibleDescription('Name is required.');
    await vi.waitFor(() => expect(screen.getByLabelText('Name *')).toHaveFocus());
    expect(createSeller).not.toHaveBeenCalled();
  });

  it('calls createManufacturer and emits success when valid', async () => {
    const user = userEvent.setup();
    const onSuccess = vi.fn();
    createManufacturer.mockResolvedValue({
      id: 'trn:manufacturer:acme',
      name: 'ACME',
      registeredCompanyName: null,
      countryCode: 'IT',
      status: 'ACTIVE',
      websiteUrl: null
    });

    render(QuickAddDrawer, {
      props: {
        target: 'manufacturer',
        existingNames: [],
        onSuccess,
        onClose: vi.fn()
      }
    });

    await user.type(screen.getByLabelText('Name *'), 'ACME');
    await user.click(screen.getByRole('button', { name: 'Save' }));

    expect(createManufacturer).toHaveBeenCalledOnce();
    expect(onSuccess).toHaveBeenCalledOnce();
  });

  it.each([
    ['manufacturer', createManufacturer],
    ['seller', createSeller],
    ['buyer', createSeller]
  ] as const)(
    'explains that the name of a %s clashes with an existing one',
    async (target, create) => {
      const user = userEvent.setup();
      const onSuccess = vi.fn();
      create.mockRejectedValue({ Conflict: { message: 'clash', error_id: 'c-1' } });

      render(QuickAddDrawer, {
        props: { target, existingNames: ['QA Twin'], onSuccess, onClose: vi.fn() }
      });

      await user.type(screen.getByLabelText('Name *'), 'QA-Twin');
      await user.click(screen.getByRole('button', { name: 'Save' }));

      const message = `A ${target} with a very similar name already exists.`;
      expect(await screen.findByRole('alert')).toHaveTextContent(message);
      expect(onSuccess).not.toHaveBeenCalled();
    }
  );

  it('keeps the generic message for other failures', async () => {
    const user = userEvent.setup();
    createSeller.mockRejectedValue({ DatabaseError: { message: 'locked', error_id: 'd-1' } });

    render(QuickAddDrawer, {
      props: { target: 'seller', existingNames: [], onSuccess: vi.fn(), onClose: vi.fn() }
    });

    await user.type(screen.getByLabelText('Name *'), 'QA Twin');
    await user.click(screen.getByRole('button', { name: 'Save' }));

    expect(await screen.findByText('Could not save. Please try again.')).toBeInTheDocument();
  });

  it('is saved only once, also when Save is pressed again', async () => {
    let answer = (_seller: unknown) => {};
    createSeller.mockImplementation(() => new Promise((resolve) => (answer = resolve)));
    const user = userEvent.setup();
    const onSuccess = vi.fn();
    render(QuickAddDrawer, {
      props: { target: 'seller', existingNames: [], onSuccess, onClose: vi.fn() }
    });

    await user.type(screen.getByLabelText('Name *'), 'Model Shop');
    await user.click(screen.getByRole('button', { name: 'Save' }));
    expect(screen.getByRole('button', { name: 'Save' })).toBeDisabled();
    await user.click(screen.getByRole('button', { name: 'Save' }));
    answer({ id: 'trn:seller:model-shop', name: 'Model Shop' });

    await vi.waitFor(() => expect(onSuccess).toHaveBeenCalledOnce());
    expect(createSeller).toHaveBeenCalledOnce();
    expect(screen.getByRole('button', { name: 'Save' })).toBeEnabled();
  });

  it('shows at the website field that its address is wrong', async () => {
    const user = userEvent.setup();
    render(QuickAddDrawer, {
      props: { target: 'seller', existingNames: [], onSuccess: vi.fn(), onClose: vi.fn() }
    });

    await user.type(screen.getByLabelText('Name *'), 'Model Shop');
    await user.type(screen.getByLabelText('Website'), 'not a url');
    await user.click(screen.getByRole('button', { name: 'Save' }));

    expect(screen.getByLabelText('Website')).toBeInvalid();
    expect(screen.getByLabelText('Website')).toHaveAccessibleDescription('Invalid URL');
    expect(screen.getByLabelText('Name *')).not.toBeInvalid();
    expect(screen.getByLabelText('Country')).not.toBeInvalid();
    expect(createSeller).not.toHaveBeenCalled();
  });

  it('calls onClose when cancel is pressed', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();

    render(QuickAddDrawer, {
      props: {
        target: 'seller',
        existingNames: [],
        onSuccess: vi.fn(),
        onClose
      }
    });

    await user.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(onClose).toHaveBeenCalledOnce();
  });

  it('asks before it discards what was typed', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    render(QuickAddDrawer, {
      props: { target: 'manufacturer', existingNames: [], onSuccess: vi.fn(), onClose }
    });
    await user.type(screen.getByLabelText('Name *'), 'ACME');

    await user.click(screen.getByRole('button', { name: 'Close' }));
    await user.click(await screen.findByRole('button', { name: 'Keep editing' }));
    expect(onClose).not.toHaveBeenCalled();
    expect(screen.getByLabelText('Name *')).toHaveValue('ACME');

    await user.click(screen.getByRole('button', { name: 'Close' }));
    await user.click(await screen.findByRole('button', { name: 'Discard' }));
    expect(onClose).toHaveBeenCalledOnce();
  });

  it('closes without a question when nothing was changed', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    const initialValues = { name: 'ACME', countryCode: 'it' };
    render(QuickAddDrawer, {
      props: { target: 'seller', existingNames: [], initialValues, onSuccess: vi.fn(), onClose }
    });
    await user.click(screen.getByRole('button', { name: 'Close' }));
    expect(onClose).toHaveBeenCalledOnce();
  });

  describe('name without letters or digits', () => {
    const refusal = {
      ValidationError: {
        fields: {
          name: [{ code: 'error_name_without_letters_or_digits', message: null, params: {} }]
        },
        error_id: 'v-2'
      }
    };

    it.each(['seller', 'buyer', 'manufacturer'] as const)(
      'explains at the name field why a %s is refused',
      async (target) => {
        createSeller.mockRejectedValue(refusal);
        createManufacturer.mockRejectedValue(refusal);
        const user = userEvent.setup();
        const onSuccess = vi.fn();
        render(QuickAddDrawer, {
          props: { target, existingNames: [], onSuccess, onClose: vi.fn() }
        });

        await user.type(screen.getByLabelText('Name *'), '!!!');
        await user.click(screen.getByRole('button', { name: 'Save' }));

        const message = 'The name needs a letter or digit.';
        expect(await screen.findByText(message)).toBeInTheDocument();
        const input = screen.getByLabelText('Name *');
        expect(input).toHaveAttribute('aria-invalid', 'true');
        expect(input).toHaveAccessibleDescription(message);
        expect(screen.queryByText('Could not save. Please try again.')).not.toBeInTheDocument();
        expect(onSuccess).not.toHaveBeenCalled();

        createSeller.mockResolvedValue({ name: '鉄道模型' });
        createManufacturer.mockResolvedValue({ name: '鉄道模型' });
        await user.clear(input);
        await user.type(input, '鉄道模型');
        await user.click(screen.getByRole('button', { name: 'Save' }));

        expect(onSuccess).toHaveBeenCalledOnce();
        expect(screen.queryByText(message)).not.toBeInTheDocument();
      }
    );

    it('keeps the general message when the name is refused for another reason', async () => {
      createSeller.mockRejectedValue({
        ValidationError: {
          fields: {
            name: [{ code: 'invalid', message: 'length is greater than 200', params: {} }]
          },
          error_id: 'v-3'
        }
      });
      const user = userEvent.setup();
      render(QuickAddDrawer, {
        props: { target: 'seller', existingNames: [], onSuccess: vi.fn(), onClose: vi.fn() }
      });

      await user.type(screen.getByLabelText('Name *'), 'Model Shop');
      await user.click(screen.getByRole('button', { name: 'Save' }));

      expect(await screen.findByText('Could not save. Please try again.')).toBeInTheDocument();
    });
  });

  describe('country', () => {
    const refusal = {
      ValidationError: {
        fields: {
          countryCode: [
            { code: 'unknown_country', message: 'unknown country code: ZZ', params: {} }
          ]
        },
        error_id: 'v-1'
      }
    };

    async function saveWithCountry(
      country: RegExp,
      props: Partial<ComponentProps<typeof QuickAddDrawer>>
    ) {
      const user = userEvent.setup();
      const onSuccess = vi.fn();
      render(QuickAddDrawer, {
        props: { target: 'seller', existingNames: [], onSuccess, onClose: vi.fn(), ...props }
      });
      await user.type(screen.getByLabelText('Name *'), 'Model Shop');
      await user.click(screen.getByLabelText('Country'));
      await user.click(await screen.findByRole('button', { name: country }));
      await user.click(screen.getByRole('button', { name: 'Save' }));
      return onSuccess;
    }

    it('sends the country of a new seller', async () => {
      createSeller.mockResolvedValue({ id: 'trn:seller:model-shop', name: 'Model Shop' });

      const onSuccess = await saveWithCountry(/Italy/, {});

      expect(createSeller).toHaveBeenCalledWith(expect.objectContaining({ countryCode: 'IT' }));
      expect(onSuccess).toHaveBeenCalledOnce();
    });

    it.each([
      { action: 'create', props: {} },
      {
        action: 'update',
        props: { onSubmit: async () => ({ ok: false as const, error: normalizeError(refusal) }) }
      }
    ])('explains that the country is unknown on $action', async ({ props }) => {
      createSeller.mockRejectedValue(refusal);

      const onSuccess = await saveWithCountry(/Italy/, props);

      expect(await screen.findByText('Unknown country.')).toBeInTheDocument();
      expect(screen.getByLabelText('Country')).toHaveAttribute('aria-invalid', 'true');
      expect(screen.queryByText('Could not save. Please try again.')).not.toBeInTheDocument();
      expect(onSuccess).not.toHaveBeenCalled();
    });

    it('finds a country by its name', async () => {
      const user = userEvent.setup();
      render(QuickAddDrawer, {
        props: { target: 'seller', existingNames: [], onSuccess: vi.fn(), onClose: vi.fn() }
      });

      await user.click(screen.getByLabelText('Country'));
      await user.type(await screen.findByPlaceholderText('Search...'), 'germany');
      expect(screen.queryByRole('button', { name: /Georgia/ })).not.toBeInTheDocument();
      await user.click(screen.getByRole('button', { name: /Germany/ }));

      expect(screen.getByLabelText('Country')).toHaveTextContent('Germany (DE)');
    });

    it('shows a stored code that is not a country, and refuses to save it again', async () => {
      const user = userEvent.setup();
      const onSubmit = vi.fn().mockResolvedValue({ ok: true, data: { name: 'Model Shop' } });
      render(QuickAddDrawer, {
        props: {
          target: 'seller',
          existingNames: [],
          initialValues: { name: 'Model Shop', countryCode: 'SP' },
          onSubmit,
          onSuccess: vi.fn(),
          onClose: vi.fn()
        }
      });
      expect(screen.getByLabelText('Country')).toHaveTextContent('SP');

      await user.click(screen.getByRole('button', { name: 'Save' }));
      expect(await screen.findByText('Unknown country.')).toBeInTheDocument();
      expect(onSubmit).not.toHaveBeenCalled();

      await user.click(screen.getByLabelText('Country'));
      await user.click(await screen.findByRole('button', { name: /Spain/ }));
      await user.click(screen.getByRole('button', { name: 'Save' }));
      expect(onSubmit).toHaveBeenCalledExactlyOnceWith(
        expect.objectContaining({ countryCode: 'ES' })
      );
    });
  });
});

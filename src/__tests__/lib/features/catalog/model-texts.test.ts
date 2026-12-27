import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import type { Language } from '#lib/bindings.ts';
import LanguageFallbackBadge from '#lib/components/LanguageFallbackBadge.svelte';
import * as m from '#lib/paraglide/messages.js';
import type { RailwayModel } from '#lib/types/railway-model.ts';
import ModelTextsDrawer from '#lib/features/catalog/components/ModelTextsDrawer.svelte';
import RailwayModelCardHeader from '#lib/features/catalog/components/RailwayModelCardHeader.svelte';

const commands = vi.hoisted(() => ({
  getRailwayModelTranslations: vi.fn(),
  updateRailwayModelTexts: vi.fn()
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));

const id = 'trn:railway-model:acme:60100';
const none = { en: null, it: null, de: null, fr: null };

const model = (description: string, descriptionLang: Language) =>
  ({
    id,
    manufacturer: 'ACME',
    product_code: '60100',
    description,
    descriptionLang,
    rolling_stock: []
  }) as unknown as RailwayModel;

describe('LanguageFallbackBadge', () => {
  it('names the language the text is in', () => {
    render(LanguageFallbackBadge, { lang: 'de' });
    expect(screen.getByText('DE')).toBeInTheDocument();
    expect(screen.getByTitle('Shown in German')).toBeInTheDocument();
  });

  it('is left out for the language in use', () => {
    render(LanguageFallbackBadge, { lang: 'en' });
    expect(screen.queryByText('EN')).not.toBeInTheDocument();
  });
});

describe('the description of a model', () => {
  const input = () =>
    screen.getByRole<HTMLInputElement>('textbox', { name: m.railway_model_field_description() });

  function renderHeader(value: RailwayModel) {
    const onDescriptionSave = vi.fn().mockResolvedValue(undefined);
    render(RailwayModelCardHeader, {
      model: value,
      editable: true,
      reference: { lang: 'it', text: 'Testo italiano' },
      onDescriptionSave
    });
    return onDescriptionSave;
  }

  it('starts empty when the text shown is of another language, and saves nothing by itself', async () => {
    const user = userEvent.setup();
    const onSave = renderHeader(model('Tartaruga', 'it'));
    await user.click(screen.getByRole('button', { name: 'Tartaruga' }));

    expect(input().value).toBe('');
    expect(screen.getByText('Testo italiano')).toBeInTheDocument();
    await user.tab();
    await waitFor(() => expect(screen.queryByRole('textbox')).not.toBeInTheDocument());
    expect(onSave).not.toHaveBeenCalled();
  });

  it('is saved once written', async () => {
    const user = userEvent.setup();
    const onSave = renderHeader(model('Tartaruga', 'it'));
    await user.click(screen.getByRole('button', { name: 'Tartaruga' }));
    await user.type(input(), 'Turtle{Enter}');
    expect(onSave).toHaveBeenCalledWith('Turtle');
  });

  it('starts from the text in the language in use', async () => {
    const user = userEvent.setup();
    renderHeader(model('Turtle', 'en'));
    await user.click(screen.getByRole('button', { name: 'Turtle' }));
    expect(input().value).toBe('Turtle');
  });
});

describe('ModelTextsDrawer', () => {
  const description = (language: string) =>
    screen.getByLabelText<HTMLInputElement>(`Description: ${language}`);
  const save = () => screen.getByRole('button', { name: m.common_save() });

  beforeEach(() => {
    vi.clearAllMocks();
    commands.getRailwayModelTranslations.mockResolvedValue({
      railwayModelId: id,
      description: { ...none, it: 'Tartaruga' },
      details: none
    });
    commands.updateRailwayModelTexts.mockResolvedValue(null);
  });

  async function renderDrawer() {
    const props = { railwayModelId: id, onSaved: vi.fn(), onClose: vi.fn() };
    render(ModelTextsDrawer, props);
    await waitFor(() => expect(description('Italian')).toBeInTheDocument());
    return props;
  }

  it('leaves missing languages empty and saves them as such', async () => {
    const user = userEvent.setup();
    const { onSaved, onClose } = await renderDrawer();
    expect(description('Italian').value).toBe('Tartaruga');
    expect(description('English').value).toBe('');

    await user.type(description('German'), 'Schildkröte');
    await user.click(save());

    await waitFor(() => expect(onSaved).toHaveBeenCalled());
    expect(onClose).toHaveBeenCalled();
    expect(commands.updateRailwayModelTexts).toHaveBeenCalledWith({
      railwayModelId: id,
      description: { ...none, it: 'Tartaruga', de: 'Schildkröte' },
      details: none
    });
  });

  it('needs a description in one language at least', async () => {
    const user = userEvent.setup();
    await renderDrawer();
    await user.clear(description('Italian'));
    await user.click(save());

    expect(screen.getByText(m.model_texts_validation_description())).toBeInTheDocument();
    expect(commands.updateRailwayModelTexts).not.toHaveBeenCalled();
  });

  it('stays open when saving fails', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.updateRailwayModelTexts.mockRejectedValue(new Error('locked'));
    const user = userEvent.setup();
    const { onClose } = await renderDrawer();
    await user.type(description('English'), 'Turtle');
    await user.click(save());

    expect(await screen.findByText(new RegExp(m.model_texts_error_save()))).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
  });
});

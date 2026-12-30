import { expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import SettingsForm from '#lib/components/SettingsForm.svelte';
import * as m from '#lib/paraglide/messages.js';

vi.mock('$app/forms', () => import('../../mocks/submittable-forms'));

// Uses the real superforms, which resets a form once it is submitted successfully
it('keeps the changes until the page says that they are saved', async () => {
  const onsubmit = vi.fn();
  render(SettingsForm, {
    settings: {
      currency: 'EUR',
      measureUnit: 'Metric',
      favouriteScale: 'H0',
      powerMethod: 'DC',
      language: 'en',
      theme: 'steampunk-dark',
      has_completed_onboarding: false,
      catalogueBaseUrl: 'https://example.com/models',
      developerMode: false
    },
    onsubmit
  });
  const url = screen.getByRole('textbox', { name: m.settings_catalogue_url_label() });
  await fireEvent.input(url, { target: { value: 'https://example.com/other' } });

  await fireEvent.click(screen.getByRole('button', { name: m.save_button() }));

  await waitFor(() => expect(onsubmit).toHaveBeenCalledOnce());
  await vi.advanceTimersByTimeAsync(50);
  expect(url).toHaveValue('https://example.com/other');
  expect(screen.getByText(m.settings_unsaved_changes())).toBeInTheDocument();
});

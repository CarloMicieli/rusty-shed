import type { BeforeNavigate } from '$app/navigation';
import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import SettingsForm from '#lib/components/SettingsForm.svelte';
import { holdNavigation } from '#lib/navigation-guard.ts';
import * as m from '#lib/paraglide/messages.js';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', async (importOriginal) => ({
  ...(await importOriginal<typeof import('$app/navigation')>()),
  goto
}));
vi.mock('$app/forms', () => import('../../mocks/submittable-forms'));

const saved = 'https://example.com/models';
const changed = 'https://example.com/other';

function setup(onsubmit = vi.fn().mockResolvedValue(true)) {
  goto.mockClear();
  render(SettingsForm, {
    settings: {
      currency: 'EUR',
      measureUnit: 'Metric',
      favouriteScale: 'H0',
      powerMethod: 'DC',
      language: 'en',
      theme: 'steampunk-dark',
      has_completed_onboarding: false,
      catalogueBaseUrl: saved,
      developerMode: false
    },
    onsubmit
  });
  return onsubmit;
}

const field = () => document.querySelector<HTMLInputElement>('#catalogue-url')!;
const enter = (value: string) => fireEvent.input(field(), { target: { value } });
const answer = async (name: string) => {
  const dialog = await screen.findByRole('alertdialog');
  const button = [...dialog.querySelectorAll('button')].find(
    (candidate) => candidate.textContent?.trim() === name
  );
  await fireEvent.click(button!);
};

/** Follows a link to the collection, and tells whether the form held it */
function leave(): boolean {
  return holdNavigation({
    type: 'link',
    to: { url: new URL('http://localhost/collection') },
    willUnload: false,
    cancel: vi.fn()
  } as unknown as BeforeNavigate);
}

describe('leaving the settings', () => {
  it('asks nothing without changes', async () => {
    setup();
    expect(leave()).toBe(false);

    await enter(changed);
    await enter(saved);
    expect(screen.queryByText(m.settings_unsaved_changes())).not.toBeInTheDocument();
    expect(leave()).toBe(false);
  });

  it('stays on the page to keep editing', async () => {
    const onsubmit = setup();
    await enter(changed);
    expect(leave()).toBe(true);
    await answer(m.drawer_discard_cancel());

    await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());
    expect(field()).toHaveValue(changed);
    expect(onsubmit).not.toHaveBeenCalled();
    expect(goto).not.toHaveBeenCalled();
  });

  it('leaves without the changes when they are discarded', async () => {
    const onsubmit = setup();
    await enter(changed);
    leave();
    await answer(m.drawer_discard_confirm());

    await waitFor(() => expect(goto).toHaveBeenCalledOnce());
    expect(onsubmit).not.toHaveBeenCalled();
    expect(leave()).toBe(false);
  });

  it('leaves once the changes are saved', async () => {
    const onsubmit = setup();
    await enter(changed);
    leave();
    await answer(m.save_button());

    await waitFor(() => expect(goto).toHaveBeenCalledOnce());
    expect(onsubmit).toHaveBeenCalledWith(expect.objectContaining({ catalogueBaseUrl: changed }));
  });

  it('stays on the page when saving fails, and saving again later does not leave', async () => {
    const onsubmit = setup(vi.fn().mockResolvedValueOnce(false).mockResolvedValue(true));
    await enter(changed);
    leave();
    await answer(m.save_button());
    await waitFor(() => expect(onsubmit).toHaveBeenCalledOnce());

    await fireEvent.click(await screen.findByRole('button', { name: m.save_button() }));
    await waitFor(() => expect(onsubmit).toHaveBeenCalledTimes(2));
    expect(goto).not.toHaveBeenCalled();
    expect(field()).toHaveValue(changed);
  });

  it('shows a wrong value instead of leaving', async () => {
    const onsubmit = setup();
    await enter('not an address');
    leave();
    await answer(m.save_button());

    await waitFor(() => expect(field()).toBeInvalid());
    expect(onsubmit).not.toHaveBeenCalled();
    expect(goto).not.toHaveBeenCalled();
  });
});

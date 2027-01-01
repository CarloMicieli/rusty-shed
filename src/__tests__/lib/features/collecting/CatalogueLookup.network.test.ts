import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';

const commands = vi.hoisted(() => ({
  lookupCatalogueModel: vi.fn(),
  hasNetworkAccess: vi.fn(),
  openNetworkSettings: vi.fn()
}));
vi.mock('#lib/bindings.ts', async (importOriginal) => ({
  ...(await importOriginal<typeof import('#lib/bindings.ts')>()),
  commands
}));

import CatalogueLookup from '#lib/features/collecting/components/CatalogueLookup.svelte';
import { toaster } from '#lib/toaster.ts';

const ANDROID = 'Mozilla/5.0 (Linux; Android 16; wv)';
const DESKTOP = 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15';

let isOnline = true;

function renderLookup(userAgent: string) {
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue(userAgent);
  render(CatalogueLookup, {
    manufacturerId: 'trn:manufacturer:acme',
    productCode: '1680',
    onFound: () => true
  });
}

const lookupButton = () => screen.getByRole('button', { name: m.catalogue_lookup_button() });
const settingsButton = () =>
  screen.getByRole('button', { name: m.catalogue_lookup_network_settings() });
const notice = () => screen.queryByText(m.catalogue_lookup_offline());

describe('CatalogueLookup without network access', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    isOnline = false;
    vi.spyOn(navigator, 'onLine', 'get').mockImplementation(() => isOnline);
    commands.hasNetworkAccess.mockImplementation(async () => isOnline);
    commands.openNetworkSettings.mockResolvedValue(null);
  });

  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it('is disabled on Android, and says why', () => {
    renderLookup(ANDROID);

    expect(lookupButton()).toBeDisabled();
    expect(notice()).toBeInTheDocument();
  });

  it('does not change on desktop', () => {
    renderLookup(DESKTOP);

    expect(lookupButton()).toBeEnabled();
    expect(notice()).not.toBeInTheDocument();
    expect(commands.hasNetworkAccess).not.toHaveBeenCalled();
  });

  it('opens the settings', async () => {
    renderLookup(ANDROID);
    await userEvent.click(settingsButton());

    expect(commands.openNetworkSettings).toHaveBeenCalledOnce();
  });

  it('tells when the settings can not be opened', async () => {
    const error = vi.spyOn(toaster, 'error').mockReturnValue('');
    commands.openNetworkSettings.mockRejectedValue(new Error('no activity'));
    renderLookup(ANDROID);
    await userEvent.click(settingsButton());

    await waitFor(() =>
      expect(error).toHaveBeenCalledWith(m.catalogue_lookup_network_settings_error())
    );
  });

  it.each([
    ['the network is back', () => window.dispatchEvent(new Event('online'))],
    [
      'the user is back from the settings',
      () => document.dispatchEvent(new Event('visibilitychange'))
    ]
  ])('is restored when %s', async (_, notify) => {
    renderLookup(ANDROID);
    isOnline = true;
    notify();

    await waitFor(() => expect(lookupButton()).toBeEnabled());
    expect(notice()).not.toBeInTheDocument();
  });

  it('is disabled while Android blocks only the app', async () => {
    isOnline = true;
    commands.hasNetworkAccess.mockResolvedValue(false);
    renderLookup(ANDROID);
    await waitFor(() => expect(lookupButton()).toBeDisabled());
    expect(notice()).toBeInTheDocument();

    commands.hasNetworkAccess.mockResolvedValue(true);
    document.dispatchEvent(new Event('visibilitychange'));
    await waitFor(() => expect(lookupButton()).toBeEnabled());
  });

  it('stays available when the access can not be checked', async () => {
    isOnline = true;
    commands.hasNetworkAccess.mockRejectedValue(new Error('no plugin'));
    renderLookup(ANDROID);

    await waitFor(() => expect(commands.hasNetworkAccess).toHaveBeenCalled());
    expect(lookupButton()).toBeEnabled();
  });

  it('is disabled when the network goes away', async () => {
    isOnline = true;
    renderLookup(ANDROID);
    expect(lookupButton()).toBeEnabled();

    isOnline = false;
    window.dispatchEvent(new Event('offline'));

    await waitFor(() => expect(lookupButton()).toBeDisabled());
  });
});

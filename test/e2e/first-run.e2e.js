import { expect } from '@wdio/globals';
import { mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { openInstance } from './driver.js';
import { invoke, pressUntil, navLink, waitForBackend } from './support.js';

const welcome = '//h1[normalize-space()="Welcome to Rusty Shed"]';

/** What the test chooses. None of these is the value of a new installation. */
const choices = {
  theme: 'steampunk-dark',
  favouriteScale: 'N',
  powerMethod: 'AC',
  currency: 'CHF'
};

describe('First run', () => {
  let folder;
  let instance;

  const open = async () => {
    instance = await openInstance(path.join(folder, 'data'), 4456);
    await waitForBackend(instance.session);
    return instance.session;
  };

  before(() => {
    folder = mkdtempSync(path.join(os.tmpdir(), 'rusty-shed-first-run-'));
  });

  after(async () => {
    await instance?.close();
    rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
  });

  it('welcomes the user and saves the preferences', async () => {
    const session = await open();
    const choose = (name, value) => {
      const option = `input[@name="onboarding-${name}"][@value="${value}"]`;
      return pressUntil(`//label[${option}]`, () => session.$(`//${option}`).isSelected(), session);
    };
    const title = (text) =>
      session.$(`//*[@id="onboarding-step-title"][normalize-space()="${text}"]`);
    const goOn = (next) =>
      pressUntil('//button[normalize-space()="Continue"]', () => title(next).isExisting(), session);

    // The language of a new installation is the one of the system
    await session.$('#onboarding-step-title').waitForExist();
    await choose('language', 'en');
    await title('Language and theme').waitForExist();
    await choose('theme', choices.theme);

    await goOn('Your models');
    await choose('scale', choices.favouriteScale);
    await choose('power', choices.powerMethod);
    await choose('currency', choices.currency);

    await goOn('Your collection');
    await expect(session.$('//button[contains(., "Import an archive")]')).toBeExisting();
    // Its setup isn't finished: only `pnpm tauri dev` offers it
    await expect(session.$('//button[contains(., "Google Drive")]')).not.toBeExisting();
    await pressUntil(
      '//button[contains(., "Start with an empty collection")]',
      () => session.$(navLink('/collection')).isExisting(),
      session
    );
    expect(await invoke('get_settings', {}, session)).toMatchObject({
      ...choices,
      language: 'en',
      has_completed_onboarding: true
    });
  });

  it('keeps data and settings after a restart', async () => {
    await invoke('create_wishlist', { input: { name: 'E2E Kept List' } }, instance.session);
    await instance.close();

    const session = await open();
    await session.$(navLink('/wishlists')).waitForExist();
    await expect(session.$(welcome)).not.toBeExisting();
    expect(await invoke('get_settings', {}, session)).toMatchObject({ ...choices, language: 'en' });

    await session.execute(() => window.location.assign('/wishlists'));
    await expect(session.$('main')).toHaveText(expect.stringContaining('E2E Kept List'));
  });
});

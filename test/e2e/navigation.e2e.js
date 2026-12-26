import { $, browser, expect } from '@wdio/globals';
import { mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { openInstance } from './driver.js';
import { goTo, press, pressUntil, startApp } from './support.js';

/** Whether a link is inside the visible part of the list of the sidebar, which scrolls */
const isInView = (path) =>
  browser.execute((href) => {
    const link = document.querySelector(`nav ul a[href="${href}"]`);
    const list = link.closest('ul').parentElement.getBoundingClientRect();
    const { top, bottom } = link.getBoundingClientRect();
    return top >= list.top && bottom <= list.bottom;
  }, path);

describe('Navigation', () => {
  before(async () => {
    await startApp();
  });

  it('shows the open page in the sidebar when it is reached without it', async () => {
    await goTo('/finance');
    await goTo('/dashboard');
    await browser.waitUntil(() => isInView('/dashboard'));
    expect(await isInView('/finance')).toBe(false);

    await browser.back();
    await expect($('nav ul a[href="/finance"][aria-current="page"]')).toBeExisting();
    await browser.waitUntil(() => isInView('/finance'));
  });
});

describe('Closing the window', () => {
  let folder;
  let instance;

  before(() => {
    folder = mkdtempSync(path.join(os.tmpdir(), 'rusty-shed-close-'));
  });

  after(async () => {
    await instance?.close();
    rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
  });

  it('asks about unsaved settings first', async () => {
    instance = await openInstance(path.join(folder, 'data'), 4456);
    const { session } = instance;
    await startApp(session);
    // The app read its settings before the test changed them
    await session.execute(() => window.location.assign('/settings'));
    const url = session.$('#catalogue-url');
    await url.waitForExist();
    await url.setValue('http://localhost:9999');

    const question = '[role="alertdialog"]';
    const answer = (name) => `//*[@role="alertdialog"]//button[normalize-space()="${name}"]`;
    // The same request as the close button of the window makes
    const requestClose = async () => {
      await session.execute(() => void window.__TAURI__.window.getCurrentWindow().close());
      await session.$(question).waitForExist();
    };

    await requestClose();
    await pressUntil(
      answer('Keep editing'),
      async () => !(await session.$(question).isExisting()),
      session
    );
    await expect(url).toHaveValue('http://localhost:9999');

    await requestClose();
    await press(session.$(answer('Discard')), session);
    await session.waitUntil(
      () =>
        session.getWindowHandles().then(
          (handles) => handles.length === 0,
          () => true
        ),
      { timeoutMsg: 'The window did not close' }
    );
  });
});

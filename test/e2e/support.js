import { $, browser, expect } from '@wdio/globals';

/** Calls a backend command, for the data the test needs but is not about */
export async function invoke(command, args = {}, session = browser) {
  const answer = await session.executeAsync(
    (name, input, done) => {
      window.__TAURI_INTERNALS__.invoke(name, input).then(
        (value) => done({ value }),
        (error) => done({ error: JSON.stringify(error) })
      );
    },
    command,
    args
  );
  if (answer.error) throw new Error(`${command}: ${answer.error}`);
  return answer.value;
}

export function today() {
  const now = new Date();
  const pad = (value) => String(value).padStart(2, '0');
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

/** Waits for the app and gives it settings and a database */
export async function startApp(session = browser) {
  await session.waitUntil(
    () => session.execute(() => typeof window.__TAURI_INTERNALS__?.invoke === 'function'),
    { timeout: 120_000, timeoutMsg: 'The Tauri bridge did not become ready' }
  );
  const settings = { language: 'en', currency: 'EUR', hasCompletedOnboarding: true };
  await invoke('update_settings', { input: settings }, session);
  await invoke('init_database', {}, session);
}

export const dialog = (title) =>
  $(`//*[@role="dialog"][@aria-labelledby=//h2[normalize-space()="${title}"]/@id]`);
export const buttonIn = (parent, name) => parent.$(`.//button[normalize-space()="${name}"]`);

/**
 * Clicks an element once it stands still. When the page moves between the press and the release of
 * the mouse button, the release lands on something else and the click is lost.
 */
export async function press(element) {
  await element.waitForStable();
  await element.click();
}

/** Clicks an element, again if needed, until the click has had its effect */
export async function pressUntil(selector, done) {
  await browser.waitUntil(
    async () => {
      if (await done()) return true;
      await press($(selector));
      return browser.waitUntil(done, { timeout: 5_000 }).catch(() => false);
    },
    { timeoutMsg: `Clicking ${selector} had no effect` }
  );
}

export async function goTo(path) {
  await pressUntil(
    `nav a[href="${path}"]`,
    async () => new URL(await browser.getUrl()).pathname === path
  );
}

/** Opens a searchable list and picks the option with a text */
export async function pick(id, label) {
  const popover = '[data-popover-content]';
  await pressUntil(`#${id}`, () => $(popover).isExisting());
  await $(popover).$('input').setValue(label);
  await pressUntil(
    `//*[@data-popover-content]//button[contains(., "${label}")]`,
    async () => !(await $(popover).isExisting())
  );
  // WebDriver finds no visible text in the button, although it is there
  await expect($(`#${id}`)).toHaveProperty('textContent', expect.stringContaining(label));
}

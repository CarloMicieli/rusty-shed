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

/** Waits until the page can call the backend */
export async function waitForBackend(session = browser) {
  await session.waitUntil(
    () => session.execute(() => typeof window.__TAURI_INTERNALS__?.invoke === 'function'),
    { timeout: 120_000, timeoutMsg: 'The Tauri bridge did not become ready' }
  );
}

/** Waits for the app and gives it settings and a database */
export async function startApp(session = browser) {
  await waitForBackend(session);
  const settings = { language: 'en', currency: 'EUR', hasCompletedOnboarding: true };
  await invoke('update_settings', { input: settings }, session);
  await invoke('init_database', {}, session);
}

/** Puts a locomotive in the collection */
export async function addLocomotive({ productCode, description, roadNumber }) {
  const [manufacturer] = await invoke('get_manufacturers');
  const prototypes = await invoke('get_prototypes', { lang: 'en' });
  const locomotive = prototypes.find(({ category }) => category === 'LOCOMOTIVE');
  const railwayModelId = await invoke('create_railway_model', {
    args: {
      manufacturerId: manufacturer.id,
      productCode,
      description: { en: description },
      powerMethod: 'DC',
      scale: 'H0',
      epoch: 'IV',
      category: 'LOCOMOTIVES',
      rollingStocks: [{ prototype: { kind: 'existing', id: locomotive.id }, roadNumber }]
    }
  });
  await invoke('add_collection_item', {
    args: {
      railwayModelId,
      priceAmount: 0,
      priceCurrency: 'EUR',
      addedDate: today(),
      purchaseDate: today()
    }
  });
  const collection = await invoke('get_collection', { lang: 'en' });
  // The other tests have models of their own
  const item = collection.items.find(
    ({ railwayModel }) => railwayModel.railwayModelId === railwayModelId
  );
  return { item, manufacturer: manufacturer.name };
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

/** Clicks what opens a dialog and returns the dialog */
export async function openDialog(selector, title) {
  await pressUntil(selector, () => dialog(title).isExisting());
  return dialog(title);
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

/** Picks from a list without a search */
export async function select(id, label) {
  const option = `//*[@role="option"][normalize-space()="${label}"]`;
  await pressUntil(`#${id}`, () => $(option).isExisting());
  await pressUntil(option, async () => !(await $(option).isExisting()));
}

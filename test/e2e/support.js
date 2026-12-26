import { $, browser, expect } from '@wdio/globals';

/** Calls a backend command, for the data the test needs but is not about */
export async function invoke(command, args = {}, session = browser) {
  const answer = await session.execute(
    async (name, input) => {
      try {
        return { value: await window.__TAURI_INTERNALS__.invoke(name, input) };
      } catch (error) {
        return { error: JSON.stringify(error) };
      }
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

/** Puts a locomotive in the collection. The rest describes its vehicle. */
export async function addLocomotive({ productCode, description, ...vehicle }) {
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
      rollingStocks: [{ prototype: { kind: 'existing', id: locomotive.id }, ...vehicle }]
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
  $(
    `//*[@role="dialog"][@aria-labelledby=//*[self::h2 or @role="heading"][normalize-space()="${title}"]/@id]`
  );
export const buttonIn = (parent, name) => parent.$(`.//button[normalize-space()="${name}"]`);

/** Whether a click on an element would land on something else */
function isCovered(element, session) {
  return session.execute((target) => {
    target.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    const { x, y, width, height } = target.getBoundingClientRect();
    const hit = document.elementFromPoint(x + width / 2, y + height / 2);
    return !target.contains(hit);
  }, element);
}

/**
 * Clicks an element once it stands still and nothing covers it. When the page moves between the
 * press and the release of the mouse button, the release lands on something else and the click is
 * lost.
 */
export async function press(element, session = browser) {
  await element.waitForStable();
  await session.waitUntil(
    async () => {
      if (!(await isCovered(await element, session))) return true;
      // A notification stays for as long as the mouse is on it
      await session.action('pointer').move({ x: 0, y: 0 }).perform();
      return false;
    },
    { timeoutMsg: 'Something covers the element to click' }
  );
  await element.click();
}

/** Clicks an element, again if needed, until the click has had its effect */
export async function pressUntil(selector, done, session = browser) {
  let clicks = 0;
  await session.waitUntil(
    async () => {
      if (await done()) return true;
      // Not silently, as it may be the application that ignores the click
      if (clicks++ > 0) console.warn(`Clicking ${selector} again: it had no effect`);
      await press(session.$(selector), session);
      return session.waitUntil(done, { timeout: 5_000 }).catch(() => false);
    },
    { timeoutMsg: `Clicking ${selector} had no effect` }
  );
}

/** Clicks what opens a dialog and returns the dialog */
export async function openDialog(selector, title) {
  await pressUntil(selector, () => dialog(title).isExisting());
  return dialog(title);
}

/** Picks an action from the menu of a row or a page */
export async function chooseAction(menu, action) {
  const item = `//*[@role="menuitem"][normalize-space()="${action}"]`;
  await pressUntil(menu, () => $(item).isExisting());
  await pressUntil(item, async () => !(await $(item).isExisting()));
}

/** Confirms what cannot be undone */
export async function confirm(action) {
  await press($(`//*[@role="alertdialog"]//button[normalize-space()="${action}"]`));
  await $('[role="alertdialog"]').waitForExist({ reverse: true });
}

/** The item of the sidebar with the pages that don't fit */
export const sidebarMore = 'nav button[aria-haspopup="menu"]';

/** A link of the navigation, without the bar of the small screens, which is there but hidden */
export const navLink = (path) => `:not(.fixed) > nav a[href="${path}"]`;

/** Opens a page from the navigation. `landing` is where it leads, for a link that redirects. */
export async function goTo(path, landing = path) {
  const isThere = async () => new URL(await browser.getUrl()).pathname === landing;
  const link = navLink(path);
  const inMenu = `[role="menuitem"][href="${path}"]`;
  await browser.waitUntil(
    async () => (await $(link).isExisting()) || (await $(sidebarMore).isExisting())
  );
  if (await $(link).isExisting()) return pressUntil(link, isThere);
  await pressUntil(sidebarMore, () => $(inMenu).isExisting());
  await pressUntil(inMenu, isThere);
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
  await expect($(`#${id}`)).toHaveElementProperty('textContent', expect.stringContaining(label));
}

/** Picks from a list without a search */
export async function select(id, label) {
  const option = `//*[@role="option"][normalize-space()="${label}"]`;
  await pressUntil(`#${id}`, () => $(option).isExisting());
  await pressUntil(option, async () => !(await $(option).isExisting()));
}

/**
 * Writes the fields of a form, given as selectors with their values. Just after a list closes, the
 * focus can jump back while the text is being typed, and part of it lands in another field.
 */
export async function fill(fields) {
  const entries = Object.entries(fields);
  await browser.waitUntil(
    async () => {
      for (const [selector, value] of entries) await $(selector).setValue(value);
      for (const [selector, value] of entries) {
        if ((await $(selector).getValue()) !== value) return false;
      }
      return true;
    },
    { timeoutMsg: `The fields did not keep their values: ${Object.keys(fields).join(', ')}` }
  );
}

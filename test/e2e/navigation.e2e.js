import { $, browser, expect } from '@wdio/globals';
import { mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { openInstance } from './driver.js';
import {
  buttonIn,
  dialog,
  goTo,
  invoke,
  navLink,
  openDialog,
  press,
  pressUntil,
  sidebarMore,
  startApp
} from './support.js';

/** How the list of the sidebar fits in the space it has */
const measureSidebar = () =>
  browser.execute(() => {
    const list = document.querySelector('nav ul').parentElement.parentElement;
    return {
      window: `${window.innerWidth}x${window.innerHeight}`,
      overflow: list.scrollHeight - list.clientHeight,
      isExpanded: document.querySelector('nav h1') !== null
    };
  });

describe('Navigation', () => {
  before(async () => {
    await startApp();
    await browser.refresh();
  });

  after(async () => {
    await invoke('update_settings', { input: { language: 'en', developerMode: false } });
    await browser.refresh();
  });

  it('opens a form with a shortcut', async () => {
    await goTo('/dashboard');
    await browser.keys(['Control', 'n']);
    await dialog('Add purchase').waitForExist();
    // The form loads its lists first, then its first field takes the focus
    await browser.waitUntil(() => $('#purchase-seller').isFocused(), {
      timeoutMsg: 'The focus did not go to the first field'
    });
    await browser.keys('Escape');
    await dialog('Add purchase').waitForExist({ reverse: true });
  });

  it('starts each page from its top, with the header at rest', async () => {
    const scrollPage = (top) =>
      browser.execute((value) => {
        const scroller = document.querySelector('main > div');
        if (value !== undefined) scroller.scrollTop = value;
        return scroller.scrollTop;
      }, top);
    const raised = $('[data-scrolled] > header');
    await goTo('/settings');
    await $('//main//button[@role="tab"][normalize-space()="Preferences"]').waitForExist();
    await expect(raised).not.toBeExisting();
    expect(await scrollPage(200)).toBeGreaterThan(0);
    await raised.waitForExist();

    await goTo('/dashboard');
    await raised.waitForExist({ reverse: true });
    expect(await scrollPage()).toBe(0);
  });

  it('opens a page of the More menu with the keyboard', async () => {
    await goTo('/dashboard');
    const more = $(sidebarMore);
    await expect(more).not.toHaveAttribute('aria-current');
    await browser.execute((selector) => document.querySelector(selector).focus(), sidebarMore);
    await browser.keys('Enter');
    await $('[role="menu"]').waitForExist();
    await browser.keys('Escape');
    await $('[role="menu"]').waitForExist({ reverse: true });
    await browser.waitUntil(() => more.isFocused());

    await browser.keys('Enter');
    const publications = $('[role="menuitem"][href="/publications"]');
    await publications.waitForExist();
    await browser.waitUntil(async () => {
      if (await publications.isFocused()) return true;
      await browser.keys('ArrowDown');
      return false;
    });
    await browser.keys('Enter');
    await browser.waitUntil(
      async () => new URL(await browser.getUrl()).pathname === '/publications'
    );
    await expect(more).toHaveAttribute('aria-current', 'true');
  });

  describe('in a small window', () => {
    /** Whether a click on the header, at the search button, would land on the header */
    const isHeaderReachable = () =>
      browser.execute(() => {
        const button = [...document.querySelectorAll('header button')].at(-1);
        const { x, y, width, height } = button.getBoundingClientRect();
        return button.contains(document.elementFromPoint(x + width / 2, y + height / 2));
      });

    /** What decides which of the two is on top, for a failure that happens only on CI */
    const describeLayers = () =>
      browser.execute(() => {
        const backdrop = document.querySelector('[role="presentation"].fixed');
        return JSON.stringify({
          width: window.innerWidth,
          isSmall: window.matchMedia('(width < 64rem)').matches,
          header: getComputedStyle(document.querySelector('header')).zIndex,
          backdrop: backdrop && getComputedStyle(backdrop).zIndex,
          backdropArea: backdrop?.getBoundingClientRect()
        });
      });

    before(async () => {
      // The tests of the sidebar, which run first, leave another language
      await invoke('update_settings', { input: { language: 'en' } });
      await browser.refresh();
    });

    after(async () => {
      await browser.setWindowSize(1024, 768);
      await browser.waitUntil(() => browser.execute(() => window.innerWidth === 1024));
    });

    it('covers the header while a drawer is open', async () => {
      // Its button is there with and without publications. From the page itself, the More menu
      // would stay open over it.
      await goTo('/dashboard');
      await goTo('/publications');
      await browser.setWindowSize(390, 844);
      await browser.waitUntil(() => browser.execute(() => window.innerWidth === 390));
      await browser.waitUntil(isHeaderReachable);
      // The bar has the title and the action, and the page starts with its content
      await expect($('header h1')).toHaveElementProperty('textContent', 'Publications');
      await expect($('main h1')).not.toBeExisting();

      const drawer = await openDialog(
        '//header//button[normalize-space()="Add publication"]',
        'Add publication'
      );
      await browser
        .waitUntil(async () => !(await isHeaderReachable()), { timeout: 10_000 })
        .catch(async () => {
          throw new Error(`The header is above the drawer: ${await describeLayers()}`);
        });

      await press(buttonIn(drawer, 'Cancel'));
      await drawer.waitForExist({ reverse: true });
      await browser.waitUntil(isHeaderReachable);
    });

    it('has controls for a finger in the form of a model', async () => {
      await browser.setWindowSize(1024, 768);
      await goTo('/wishlists');
      await browser.setWindowSize(390, 844);
      await browser.waitUntil(() => browser.execute(() => window.innerWidth === 390));
      const drawer = await openDialog('//nav//button[normalize-space()="Add"]', 'Add');
      await press(drawer.$('.//*[self::button or self::a][contains(., "Wishlist item")]'));
      await $('#model-info-product-code').waitForExist();

      const sizes = await browser.execute(() => {
        const form = document.querySelector('#model-info-product-code').closest('[role="dialog"]');
        return [...form.querySelectorAll('button, input:not([type="hidden"]), textarea')]
          .filter((control) => control.offsetWidth > 0 && !control.closest('[aria-hidden="true"]'))
          .map((control) => ({
            name: control.id || control.getAttribute('aria-label') || control.textContent.trim(),
            width: control.offsetWidth,
            height: control.offsetHeight
          }));
      });
      expect(sizes.length).toBeGreaterThan(20);
      expect(sizes.filter(({ width, height }) => width < 44 || height < 44)).toEqual([]);
      await browser.keys('Escape');
      await $('#model-info-product-code').waitForExist({ reverse: true });
    });
  });

  it('has a sidebar without a scrollbar when debug is not in it', async () => {
    await invoke('update_settings', { input: { language: 'en', developerMode: false } });
    await browser.refresh();
    await $(sidebarMore).waitForExist();
    await expect($(navLink('/debug'))).not.toBeExisting();
    expect(await measureSidebar()).toMatchObject({ overflow: 0, isExpanded: true });

    await press($('nav:has(h1) button:not([aria-haspopup])'));
    await browser.waitUntil(async () => !(await measureSidebar()).isExpanded);
    // Without debug there is room for every page
    await $(sidebarMore).waitForExist({ reverse: true });
    await expect($(navLink('/prototypes'))).toBeExisting();
    expect(await measureSidebar()).toMatchObject({ overflow: 0 });
  });

  // In developer mode, as debug takes some of the space
  const languages = { en: 'More', it: 'Altro', de: 'Mehr', fr: 'Plus' };
  for (const [language, more] of Object.entries(languages)) {
    it(`has a sidebar without a scrollbar (${language})`, async () => {
      await invoke('update_settings', { input: { language, developerMode: true } });
      await browser.refresh();
      await $(sidebarMore).waitForExist();
      // WebDriver finds no visible text in the button, although it is there
      await expect($(sidebarMore)).toHaveElementProperty(
        'textContent',
        expect.stringContaining(more)
      );
      const expanded = await measureSidebar();
      expect(expanded).toMatchObject({ window: '1024x768', overflow: 0, isExpanded: true });

      await press($('nav:has(h1) button:not([aria-haspopup])'));
      await browser.waitUntil(async () => !(await measureSidebar()).isExpanded);
      await expect($(sidebarMore)).toBeExisting();
      expect(await measureSidebar()).toMatchObject({ overflow: 0 });
      await expect($(navLink('/finance'))).toBeExisting();
    });
  }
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
    await press(session.$(answer('Discard')), session).catch((error) => {
      // The window can close before it answers the click that closes it
      if (!String(error).includes('Session terminated without a reply')) throw error;
    });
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

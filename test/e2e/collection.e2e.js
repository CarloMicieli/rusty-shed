import { $, browser, expect } from '@wdio/globals';
import {
  addLocomotive,
  buttonIn,
  confirm,
  openDialog,
  goTo,
  pick,
  press,
  pressUntil,
  navLink,
  startApp
} from './support.js';

// The card of the model has notes of its own
const notes = '//main//span[normalize-space(text())="Notes"]/following-sibling::';

describe('Collection', () => {
  let manufacturer;

  before(async () => {
    await startApp();
    ({ manufacturer } = await addLocomotive({
      productCode: 'E2E-COLL',
      description: 'Collected locomotive',
      roadNumber: 'E2E 101'
    }));
    await browser.refresh();
  });

  it('finds a road number with a dot in the search bar', async () => {
    const search = $('header input[type="text"]');
    await search.setValue('E2E.101');
    await $('//header//button[contains(., "Collected locomotive")]').waitForExist();
    await browser.keys('Escape');
    await expect(search).toHaveValue('');
  });

  it('opens a model from the dropdown of the search bar', async () => {
    await $('header input[type="text"]').setValue('Collected locomotive');
    await press($('//header//button[contains(., "Collected locomotive")]'));
    await expect($('main h1')).toHaveElementProperty(
      'textContent',
      expect.stringContaining('Collected locomotive')
    );
  });

  it('finds a model and opens its page', async () => {
    await goTo('/collection');
    await $('main input[type="search"]').setValue('E2E-COLL');
    await pressUntil('//main//tr//a[contains(., "Collected locomotive")]', async () =>
      /^\/collection\/.+/.test(new URL(await browser.getUrl()).pathname)
    );
    await expect($('main h1')).toHaveElementProperty(
      'textContent',
      expect.stringContaining('Collected locomotive')
    );
  });

  it('goes back to the page that the model was opened from', async () => {
    const path = async () => new URL(await browser.getUrl()).pathname;
    const isOnModel = async () => /^\/collection\/.+/.test(await path());
    const back = '//main//a[@aria-label="Back"]';
    // The depot names the vehicle, and the model only by its product code
    const vehicle = '//main//table//tr[contains(., "E2E-COLL")]//th//a';

    await goTo('/depot');
    await pressUntil(vehicle, isOnModel);
    await pressUntil(back, async () => (await path()) === '/depot');

    // The search bar loads the app again to open a model
    await $('header input[type="text"]').setValue('Collected locomotive');
    await press($('//header//button[contains(., "Collected locomotive")]'));
    await browser.waitUntil(isOnModel);
    await pressUntil(back, async () => (await path()) === '/depot');
    await expect($(vehicle)).toBeExisting();

    await pressUntil(vehicle, isOnModel);
  });

  it('keeps an edited field', async () => {
    await pressUntil(`${notes}button`, () => $(`${notes}*//textarea`).isExisting());
    await $(`${notes}*//textarea`).setValue('Runs quietly');
    // Leaving the field saves it
    await press($(`${notes}*`).$('./preceding-sibling::span'));
    await expect($(`${notes}button`)).toHaveText('Runs quietly');

    await browser.refresh();
    await expect($(`${notes}button`)).toHaveText('Runs quietly');
  });

  it('asks before leaving the page with a form being filled in', async () => {
    const form = '#model-info-product-code';
    const path = async () => new URL(await browser.getUrl()).pathname;
    const answer = (name) =>
      press($(`//*[@role="alertdialog"]//button[normalize-space()="${name}"]`));
    await goTo('/collection');
    await pressUntil('//main//button[contains(., "Add railway model")]', () =>
      $(form).isExisting()
    );
    await $(form).setValue('E2E-LOST');

    await $(navLink('/wishlists')).click();
    await answer('Keep editing');
    await expect($(form)).toHaveValue('E2E-LOST');
    expect(await path()).toBe('/collection');

    await browser.back();
    await answer('Keep editing');
    await expect($(form)).toHaveValue('E2E-LOST');
    expect(await path()).toBe('/collection');

    await $(navLink('/wishlists')).click();
    await answer('Discard');
    await browser.waitUntil(async () => (await path()) === '/wishlists');
    await expect($(form)).not.toBeExisting();

    await browser.back();
    await browser.waitUntil(async () => (await path()) === '/collection');
  });

  it('tells that a model is owned already, and opens it', async () => {
    const description = '#model-info-description';
    await pressUntil('//main//button[contains(., "Add railway model")]', () =>
      $(description).isExisting()
    );
    await pick('model-info-manufacturer', manufacturer);
    await $('#model-info-product-code').setValue('e2e-coll');
    await expect($('[role="dialog"]')).toHaveText(expect.stringContaining('You own 1 of these.'));
    await expect($(description)).toHaveValue('Collected locomotive');
    await expect($(description)).toBeDisabled();

    await press($('//*[@role="dialog"]//a[normalize-space()="Show in the collection"]'));
    await press($('//*[@role="alertdialog"]//button[normalize-space()="Discard"]'));
    await expect($('main h1')).toHaveElementProperty(
      'textContent',
      expect.stringContaining('Collected locomotive')
    );
    await goTo('/collection');
  });

  it('asks before deleting a model with the keyboard', async () => {
    const question = '[role="alertdialog"]';
    await press($('//main//button[@aria-label="Grid view"]'));
    const card = $('//main//*[@role="button"][contains(., "Collected locomotive")]');
    await card.waitForExist();
    await browser.execute((element) => element.focus(), await card);
    await browser.keys('Tab');
    await browser.keys('Enter');
    await expect($(question)).toHaveText(expect.stringContaining('Collected locomotive'));
    await press($(question).$('.//button[normalize-space()="Cancel"]'));
    await $(question).waitForExist({ reverse: true });
    expect(new URL(await browser.getUrl()).pathname).toBe('/collection');
    await press($('//main//button[@aria-label="Table view"]'));
  });

  it('opens the menu of a condition where there is room for it', async () => {
    await pressUntil('//main//tr//a[contains(., "Collected locomotive")]', async () =>
      /^\/collection\/.+/.test(new URL(await browser.getUrl()).pathname)
    );
    const width = () => browser.execute(() => window.innerWidth);
    await browser.setWindowSize(390, 667);
    await browser.waitUntil(async () => (await width()) === 390);

    try {
      const field = $('//main//dt[normalize-space()="Box Condition"]/..//*[@role="button"]');
      await field.waitForExist();
      // Just above the navigation bar. Returns how far it was from there.
      const placeField = async () =>
        browser.execute(
          (element) => {
            let page = element.parentElement;
            while (!/auto|scroll/.test(getComputedStyle(page).overflowY)) page = page.parentElement;
            const bar = document.getElementById('bottom-navigation').getBoundingClientRect();
            const toScroll = element.getBoundingClientRect().bottom - bar.top + 8;
            page.scrollBy(0, toScroll);
            return Math.abs(toScroll);
          },
          await field
        );
      let settled = 0;
      await browser.waitUntil(async () => {
        settled = (await placeField()) < 2 ? settled + 1 : 0;
        return settled === 3;
      });
      await browser.execute((element) => element.click(), await field);
      await $('[role="listbox"]').waitForExist();

      const measure = async () =>
        browser.execute(
          (element) => {
            const box = (target) => {
              const { top, bottom } = target.getBoundingClientRect();
              return { top: Math.round(top), bottom: Math.round(bottom) };
            };
            return {
              menu: box(document.querySelector('[role="listbox"]')),
              field: box(element),
              bar: box(document.getElementById('bottom-navigation'))
            };
          },
          await field
        );
      await browser
        .waitUntil(async () => {
          // The page may still grow a little
          await placeField();
          const { menu, field, bar } = await measure();
          const isFieldInSight = field.bottom <= bar.top && bar.top - field.bottom < 40;
          return (
            isFieldInSight && menu.top >= 0 && menu.bottom > menu.top && menu.bottom <= field.top
          );
        })
        .catch(async () => {
          throw new Error(`The menu is not above its field: ${JSON.stringify(await measure())}`);
        });
      await browser.keys('Escape');
    } finally {
      await browser.setWindowSize(1024, 768);
      await browser.waitUntil(async () => (await width()) === 1024);
    }
  });

  it('sells the model', async () => {
    const sale = await openDialog('//main//button[normalize-space()="Sell item"]', 'Sell item');
    await sale.$('input[aria-label="Sale Price"]').setValue('75.00');
    await press(buttonIn(sale, 'Confirm sale'));
    await sale.waitForExist({ reverse: true });

    await browser.refresh();
    await expect($('main')).toHaveText(expect.stringContaining('€75.00'));
    await expect($('//main//*[normalize-space(text())="Sold"]')).toBeExisting();
    await expect($('//main//button[normalize-space()="Sell item"]')).not.toBeExisting();
  });

  it('corrects the sale, and then undoes it', async () => {
    const sale = await openDialog('//main//button[normalize-space()="Edit sale"]', 'Edit sale');
    await sale.$('input[aria-label="Sale Price"]').setValue('80.00');
    await press(buttonIn(sale, 'Save'));
    await sale.waitForExist({ reverse: true });
    await expect($('main')).toHaveText(expect.stringContaining('€80.00'));

    await pressUntil('//main//button[normalize-space()="Undo sale"]', () =>
      $('[role="alertdialog"]').isExisting()
    );
    await confirm('Undo sale');
    await expect($('//main//button[normalize-space()="Sell item"]')).toBeExisting();
    await expect($('//main//*[normalize-space(text())="Sold"]')).not.toBeExisting();
  });

  it('adds the vehicles of a set one after the other', async () => {
    const drawer = await openDialog(
      '//main//button[contains(., "Add rolling stock")]',
      'Add rolling stock'
    );
    await pressUntil('#proto-prototype', () => $('[data-popover-content]').isExisting());
    await press($('(//*[@data-popover-content]//button[contains(., "·")])[1]'));
    await $('#proto-road-number').setValue('E2E 201');
    await press(buttonIn(drawer, 'Save and add another'));
    await expect($('#proto-road-number')).toHaveValue('');
    await $('#proto-road-number').setValue('E2E 202');
    await press(buttonIn(drawer, 'Save'));
    await drawer.waitForExist({ reverse: true });
    await expect($('main')).toHaveText(expect.stringContaining('E2E 201'));
    await expect($('main')).toHaveText(expect.stringContaining('E2E 202'));
  });

  it('deletes a model from its page', async () => {
    const name = 'Added by mistake';
    const row = `//main//tr//a[contains(., "${name}")]`;
    const path = async () => new URL(await browser.getUrl()).pathname;
    await addLocomotive({ productCode: 'E2E-OOPS', description: name });
    await browser.refresh();
    await goTo('/collection');
    await pressUntil(row, async () => /^\/collection\/.+/.test(await path()));

    await pressUntil('//main//button[normalize-space()="Delete model"]', () =>
      $('[role="alertdialog"]').isExisting()
    );
    await confirm('Delete');
    await browser.waitUntil(async () => (await path()) === '/collection');
    await expect($(row)).not.toBeExisting();
  });
});

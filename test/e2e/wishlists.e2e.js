import { $, $$, browser, expect } from '@wdio/globals';
import {
  buttonIn,
  chooseAction,
  openDialog,
  goTo,
  invoke,
  fill,
  pick,
  press,
  pressUntil,
  select,
  startApp
} from './support.js';

const lists = '//main//*[@role="group"]/button';
const card = '//article//a[contains(., "Wished locomotive")]';
const model = `//main${card}`;

describe('Wishlists', () => {
  let manufacturer;

  before(async () => {
    await startApp();
    [manufacturer] = await invoke('get_manufacturers');
    await invoke('create_seller', { payload: { name: 'E2E Wish Shop', sellerType: 'SHOP' } });
    await browser.refresh();
  });

  it('creates a list and adds a model to it', async () => {
    await goTo('/wishlists');
    // The page reads its lists once more when it opens, and the click may be lost meanwhile
    await pressUntil('//main//button[normalize-space()="Create new list"]', () =>
      $(`${lists}[@aria-pressed="true"][contains(., "My Wish List (1)")]`).isExisting()
    );

    const drawer = await openDialog(
      '(//main//button[normalize-space()="Add railway model"])[1]',
      'Add item to wishlist'
    );
    await pick('model-info-manufacturer', manufacturer.name);
    await fill({
      '#model-info-product-code': 'E2E-WISH',
      '#model-info-description': 'Wished locomotive'
    });
    const category = drawer.$('.//label[normalize-space()="Category *"]');
    await select(await category.getAttribute('for'), 'Locomotives');
    // Those of the new list are above the epochs, and one may slide in just before the click
    await browser.waitUntil(async () => (await $$('[data-sonner-toast]').length) === 0);
    await press(drawer.$('.//button[normalize-space()="IV"]'));

    // At the end of the form, where the footer would cover the message
    const price = $('#wishlist-section-desired-price');
    await price.setValue('-5');
    await press(buttonIn(drawer, 'Save'));
    await expect(price).toBeFocused();
    await expect($('#wishlist-section-desired-price-error')).toBeDisplayedInViewport();
    await price.setValue('250');

    await press(buttonIn(drawer, 'Save'));
    await drawer.waitForExist({ reverse: true });
    await expect($(model)).toBeExisting();
  });

  it('opens the model from the global search', async () => {
    await $('header input[type="text"]').setValue('Wished locomotive');
    await browser.keys('Enter');
    const result = '//main//ol//button[contains(., "Wished locomotive")]';
    await pressUntil(result, async () => (await browser.getUrl()).includes('/items/'));
    await expect($('main')).toHaveText(expect.stringContaining('E2E-WISH'));
    await goTo('/wishlists');
  });

  it('goes back to the table that the model was opened from', async () => {
    const table = '//main//button[@title="Table View"]';
    const isTable = async () => (await $(table).getAttribute('aria-pressed')) === 'true';
    const row = '//main//tr//*[contains(text(), "Wished locomotive")]';
    await pressUntil(table, isTable);
    await pressUntil(row, async () => (await browser.getUrl()).includes('/items/'));
    await pressUntil(
      '//main//a[@aria-label="Back"]',
      async () => new URL(await browser.getUrl()).pathname === '/wishlists'
    );
    await browser.waitUntil(isTable);
    await expect($(row)).toBeExisting();
    await pressUntil('//main//button[@title="Grid View"]', async () => !(await isTable()));
  });

  it('tracks the price of a shop', async () => {
    await pressUntil(model, async () => (await browser.getUrl()).includes('/items/'));
    const drawer = await openDialog(
      '//main//button[normalize-space()="Track a price"]',
      'Track a price'
    );
    await pick('track-price-seller', 'E2E Wish Shop');
    await $('#track-price-amount').setValue('89.00');
    await press(buttonIn(drawer, 'Save'));
    await drawer.waitForExist({ reverse: true });
    await expect($('main')).toHaveText(expect.stringContaining('€89.00'));
    await expect($('main')).toHaveText(expect.stringContaining('E2E Wish Shop'));
  });

  it('moves a purchased model to the collection', async () => {
    const purchase = await openDialog(
      '//main//button[normalize-space()="Record purchase"]',
      'Record purchase'
    );
    await $('#purchase-price').setValue('85.00');
    await press(buttonIn(purchase, 'Record purchase'));
    await purchase.waitForExist({ reverse: true });

    await goTo('/wishlists');
    await pressUntil('//main//summary[contains(., "Purchased and ignored")]', () =>
      $('main details[open]').isExisting()
    );
    await expect($(`//main//details${card}`)).toBeExisting();

    await goTo('/collection');
    await $('main input[type="search"]').setValue('E2E-WISH');
    await expect($('//main//tr//a[contains(., "Wished locomotive")]')).toBeDisplayed();
  });

  it('refuses the name of another list', async () => {
    await invoke('create_wishlist', {
      input: { name: 'Christmas', notes: null, isDefault: false }
    });
    await browser.refresh();
    await goTo('/wishlists');
    await pressUntil(`${lists}[contains(., "Christmas")]`, () =>
      $(`${lists}[@aria-pressed="true"][contains(., "Christmas")]`).isExisting()
    );
    await chooseAction('//main//button[@aria-label="List actions"]', 'Rename');
    await $('input[aria-label="List name"]').setValue('my wish list (1)');
    await press($('//main//form//button[normalize-space()="Save"]'));
    await expect($('#wishlist-name-error')).toHaveText('Another list already has this name');
    await $('input[aria-label="List name"]').setValue('Birthday');
    await press($('//main//form//button[normalize-space()="Save"]'));
    await expect($(`${lists}[contains(., "Birthday")]`)).toBeExisting();
  });
});

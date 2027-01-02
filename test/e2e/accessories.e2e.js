import { readFileSync } from 'node:fs';
import { $, browser, expect } from '@wdio/globals';
import {
  buttonIn,
  chooseAction,
  dialog,
  fill,
  goTo,
  invoke,
  openDialog,
  pick,
  press,
  pressUntil,
  select,
  startApp
} from './support.js';

/** Adds what is already at home, from the empty page: the inventory is created with it */
async function addFirst(button, product, quantity) {
  const drawer = await openDialog(`//main//button[normalize-space()="${button}"]`, 'Add product');
  await pick('add-product-product', product);
  await fill({ '#add-product-quantity': String(quantity) });
  await press(buttonIn(drawer, 'Add product'));
  await drawer.waitForExist({ reverse: true });
}

/**
 * Changes a quantity in its dialog, and checks that it stays.
 *
 * The button is the one in the column of wide tables. Narrow ones have another in the product.
 */
async function changeQuantity(button, title, quantity) {
  // The first field is the quantity; for the tracks, how many are needed comes next
  const field = '(//*[@role="dialog"]//input[@type="number"])[1]';
  await pressUntil(button, () => $(field).isExisting());
  const form = $('[role="dialog"]');
  await expect(form).toHaveText(expect.stringContaining(title));
  await $(field).setValue(String(quantity));
  await press(buttonIn(form, 'Save'));
  await form.waitForExist({ reverse: true });
  await expect($(button)).toHaveText(String(quantity));
  await browser.refresh();
  await expect($(button)).toHaveText(String(quantity));
}

describe('Accessories', () => {
  before(async () => {
    await startApp();
    const [manufacturer] = await invoke('get_manufacturers');
    await invoke('create_railway_track_product', {
      input: {
        lang: 'en',
        manufacturerId: manufacturer.id,
        productCode: 'E2E-TRACK',
        description: 'E2E straight',
        trackType: 'STRAIGHT',
        trackCode: 'CODE_83',
        withRoadbed: false
      }
    });
    await invoke('create_scenery_kit_product', {
      input: {
        manufacturerId: manufacturer.id,
        productCode: 'E2E-KIT',
        scale: 'H0',
        translations: [{ lang: 'en', description: 'E2E station' }]
      }
    });
    await browser.refresh();
    await goTo('/accessories', '/accessories/tracks');
  });

  it('counts the pieces of track', async () => {
    await goTo('/accessories/tracks');
    await addFirst('Add first piece', 'E2E straight', 1);
    const drawer = await openDialog(
      '//button[normalize-space()="Add purchase"]',
      'Add track purchase'
    );
    await pick('track-purchase-product', 'E2E straight');
    await fill({ '#track-purchase-quantity': '4', '#track-purchase-price': '3.00' });
    await press(buttonIn(drawer, 'Add purchase'));
    await drawer.waitForExist({ reverse: true });

    const quantity =
      '//main//td//button[starts-with(@aria-label, "Edit quantities: E2E straight")]';
    // Those of the purchase come on top of the first one
    await expect($(quantity)).toHaveText('5');
    await changeQuantity(quantity, 'Edit quantities', 6);
  });

  it('edits the price of one piece, with a seller added from the form', async () => {
    // The comma comes before the day of the purchase: the product in the inventory has none
    await chooseAction(
      '//main//button[starts-with(@aria-label, "More actions: E2E straight,")]',
      'Edit purchase'
    );
    const drawer = dialog('Edit track purchase');
    await drawer.waitForExist();
    await expect($('#track-purchase-price')).toHaveValue('3.00');
    const seller = await openDialog(
      '//*[@role="dialog"]//button[@aria-label="Add seller"]',
      'Add seller'
    );
    await $('#quick-add-name').setValue('E2E Tracks');
    await press(buttonIn(seller, 'Save'));
    await seller.waitForExist({ reverse: true });
    await expect($('#track-purchase-seller')).toHaveElementProperty(
      'textContent',
      expect.stringContaining('E2E Tracks')
    );
    await fill({ '#track-purchase-price': '2.50' });
    await press(buttonIn(drawer, 'Save'));
    await drawer.waitForExist({ reverse: true });
    await expect($('main')).toHaveText(expect.stringContaining('10.00'));
  });

  // The web view of some systems cannot show an AVIF by itself
  it('shows an AVIF image, upright', async () => {
    const fixture = '../../src-tauri/src/media/fixtures/rotated.avif';
    const fileData = Array.from(readFileSync(new URL(fixture, import.meta.url)));
    const products = await invoke('get_railway_track_products', { lang: 'en' });
    const { track_id: id } = products.find(({ product_code }) => product_code === 'E2E-TRACK');
    await invoke('upload_image_bytes', {
      args: { image: { kind: 'track', id }, fileName: 'rotated.avif', fileData }
    });

    await goTo('/accessories/tracks');
    const image = '[role="dialog"] img:not([aria-hidden])';
    await pressUntil('//main//button[normalize-space()="E2E straight"]', () =>
      $('[role="dialog"]').isExisting()
    );
    await $(image).waitForExist();
    // The file is 32 x 16 before it is turned
    await expect($(image)).toHaveElementProperty('naturalWidth', 16);
    await expect($(image)).toHaveElementProperty('naturalHeight', 32);
    await browser.keys('Escape');
    await $('[role="dialog"]').waitForExist({ reverse: true });
  });

  it('counts the scenery kits', async () => {
    await goTo('/accessories/scenery');
    await addFirst('Add first product', 'E2E station', 2);

    const quantity = '//main//td//button[starts-with(@aria-label, "Change stock: E2E station")]';
    await expect($(quantity)).toHaveText('2');
    await changeQuantity(quantity, 'Change stock', 3);
  });

  it('adds a manufacturer that is not in the list while buying a new product', async () => {
    await goTo('/accessories/scenery');
    const purchase = await openDialog(
      '//button[normalize-space()="Add purchase"]',
      'Add scenery purchase'
    );
    const product = await openDialog(
      '//*[@role="dialog"]//button[@aria-label="New product"]',
      'New product'
    );
    await pick('scenery-manufacturer', 'E2E Small Works');
    await fill({ '#scenery-product-code': 'E2E-SMALL' });
    await select('scenery-scale', 'H0 (1:87)');
    await fill({ '#scenery-description-en': 'E2E signal box' });
    await press(buttonIn(product, 'Save'));
    await product.waitForExist({ reverse: true });

    // The purchase is still there, with the new product
    await expect($('#scenery-purchase-product')).toHaveElementProperty(
      'textContent',
      expect.stringContaining('E2E signal box')
    );
    await fill({ '#scenery-purchase-price': '9.00' });
    await press(buttonIn(purchase, 'Add purchase'));
    await purchase.waitForExist({ reverse: true });
    await expect($('main')).toHaveText(expect.stringContaining('E2E signal box'));
    const manufacturers = await invoke('get_manufacturers');
    expect(manufacturers.filter(({ name }) => name === 'E2E Small Works')).toHaveLength(1);
  });
});

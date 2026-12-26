import { $, browser, expect } from '@wdio/globals';
import {
  buttonIn,
  dialog,
  fill,
  goTo,
  invoke,
  openDialog,
  pick,
  press,
  pressUntil,
  startApp
} from './support.js';

/** Creates the first inventory, from the empty page */
async function createInventory(title, name) {
  const drawer = await openDialog('//main//button[normalize-space()="Create Inventory"]', title);
  await $('#inventory-name').setValue(name);
  await press(buttonIn(drawer, 'Create'));
  await drawer.waitForExist({ reverse: true });
}

/** Changes a quantity in its dialog, and checks that it stays */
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
    await createInventory('Create Track Inventory', 'E2E Tracks');
    const drawer = await openDialog(
      '//main//button[normalize-space()="Add First Piece"]',
      'Add Track Purchase'
    );
    await pick('track-product-select', 'E2E straight');
    await fill({ '#purchase-quantity': '4', '#purchase-price': '3.00' });
    await press(buttonIn(drawer, 'Add Purchase'));
    await drawer.waitForExist({ reverse: true });

    const quantity = '//main//button[starts-with(@aria-label, "Edit quantities: E2E straight")]';
    await expect($(quantity)).toHaveText('4');
    await changeQuantity(quantity, 'Edit quantities', 6);
  });

  it('counts the scenery kits', async () => {
    await goTo('/accessories/scenery');
    await createInventory('Create scenery inventory', 'E2E Scenery');
    await openDialog(
      '//main//button[normalize-space()="Add first product"]',
      'Add scenery purchase'
    );
    const drawer = dialog('Add scenery purchase');
    await pick('scenery-purchase-product', 'E2E station');
    await fill({ '#scenery-purchase-quantity': '2', '#scenery-purchase-price': '25.00' });
    await press(buttonIn(drawer, 'Add Purchase'));
    await drawer.waitForExist({ reverse: true });

    const quantity = '//main//button[starts-with(@aria-label, "Change stock: E2E station")]';
    await expect($(quantity)).toHaveText('2');
    await changeQuantity(quantity, 'Change stock', 3);
  });
});

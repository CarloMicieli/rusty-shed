import { $, browser, expect } from '@wdio/globals';
import {
  addLocomotive,
  buttonIn,
  dialog,
  goTo,
  invoke,
  pick,
  press,
  select,
  startApp
} from './support.js';

/** A locomotive in the collection, with its maintenance card */
async function addVehicle() {
  await startApp();
  const { item, manufacturer } = await addLocomotive({
    productCode: 'E2E-1',
    description: 'Test locomotive',
    roadNumber: 'E2E 001'
  });
  await invoke('add_maintenance_card', {
    ownedRollingStockId: item.rollingStocks[0].id
  });
  await invoke('create_seller', { payload: { name: 'E2E Shop', sellerType: 'SHOP' } });
  await browser.refresh();
  return manufacturer;
}

async function expectStock(pieces) {
  const row = $('//tr[.//th//button[normalize-space()="Close couplers"]]');
  await expect(row.$('./td[3]')).toHaveText(String(pieces));
}

describe('Log service without vehicles', () => {
  before(async () => {
    await startApp();
  });

  it('leads to the collection', async () => {
    await goTo('/dashboard');
    await press($('//main//button[normalize-space()="Log maintenance"]'));
    await press($('//*[@role="dialog"]//a[normalize-space()="Go to the collection"]'));
    await browser.waitUntil(async () => new URL(await browser.getUrl()).pathname === '/collection');
    await expect($('[role="dialog"]')).not.toBeExisting();
  });
});

describe('Spare parts', () => {
  let manufacturer;

  before(async () => {
    manufacturer = await addVehicle();
  });

  it('counts the pieces of a purchase', async () => {
    await goTo('/spare-parts');
    await press($('//main//button[normalize-space()="New product"]'));
    const product = dialog('New product');
    await press(buttonIn(product, 'Save'));
    await browser.waitUntil(() => $('#spare-product-name').isFocused(), {
      timeoutMsg: 'The focus did not go to the first wrong field'
    });
    await $('#spare-product-name').setValue('Close couplers');
    await pick('spare-product-manufacturer', manufacturer);
    await $('#spare-product-code').setValue('40270');
    await $('#spare-product-package-size').setValue('50');
    await press(buttonIn(product, 'Save'));
    await expectStock(0);
    await expect($('//main//tr[contains(., "40270")]')).toBeExisting();

    await press($('//main//button[normalize-space()="Add purchase"]'));
    const purchase = dialog('Add spare parts purchase');
    await pick('spare-purchase-product', 'Close couplers');
    await $('#spare-purchase-quantity').setValue('2');
    await $('#spare-purchase-price').setValue('8.00');
    await pick('spare-purchase-seller', 'E2E Shop');
    await expect(purchase).toHaveText(expect.stringContaining('€16.00'));
    await press(buttonIn(purchase, 'Add purchase'));
    await expectStock(100);
  });

  async function replaceCouplers(pieces) {
    await goTo('/maintenance');
    await press($('//main//div[div/h1]//button[normalize-space()="Log service"]'));
    await pick('loco-select', 'E2E 001');
    await select('maintenance-type', 'Coupler Change');
    await pick('spare-product', 'Close couplers');
    await $('#spare-pieces').setValue(String(pieces));
  }

  it('takes the pieces used by a service out of the stock', async () => {
    await replaceCouplers(4);
    await press($('//button[normalize-space()="Log event"]'));
    await $('#loco-select').waitForExist({ reverse: true });
    await goTo('/spare-parts');
    await expectStock(96);
  });

  it('refuses a service without a type', async () => {
    await goTo('/maintenance');
    await press($('//main//div[div/h1]//button[normalize-space()="Log service"]'));
    await pick('loco-select', 'E2E 001');
    await press($('//button[normalize-space()="Log event"]'));
    await expect($('#maintenance-type')).toBeFocused();
    await expect($('#maintenance-type-error')).toBeDisplayedInViewport();
    await browser.refresh();
  });

  it('refuses a service that needs more pieces than there are', async () => {
    await replaceCouplers(97);
    await expect($('#spare-pieces-error')).toHaveText(
      'Not enough in stock: 96 available, 1 more needed'
    );
    await expect($('//button[normalize-space()="Log event"]')).toBeDisabled();
    await browser.refresh();
    await goTo('/spare-parts');
    await expectStock(96);
  });

  it('counts the purchase among the spending', async () => {
    await goTo('/finance');
    await expect($('main')).toHaveText(expect.stringContaining('Spare parts €16.00'));
  });
});

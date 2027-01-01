import { $, browser, expect } from '@wdio/globals';
import {
  addLocomotive,
  buttonIn,
  dialog,
  fill,
  goTo,
  invoke,
  openDialog,
  pick,
  press,
  startApp,
  today
} from './support.js';

describe('DCC', () => {
  let decoder;

  /** Units of the decoder that are not in a vehicle. Other tests may have bought some. */
  async function available() {
    const inventory = await invoke('get_decoder_inventory');
    return inventory.find((stock) => stock.decoder.id === decoder.id).available;
  }

  before(async () => {
    await startApp();
    [decoder] = await invoke('get_decoders');
    const seller = await invoke('create_seller', {
      payload: { name: 'E2E Decoder Shop', sellerType: 'SHOP' }
    });
    await invoke('add_decoder_purchase', {
      args: {
        decoderId: decoder.id,
        quantity: 2,
        unitPrice: { amount: 3000, currency: 'EUR' },
        sellerId: seller.id,
        purchaseDate: today()
      }
    });
    await addLocomotive({
      productCode: 'E2E-DCC',
      description: 'Digital locomotive',
      roadNumber: 'E2E 301',
      control: 'DCC_READY',
      dccInterface: decoder.decoderInterface
    });
    await browser.refresh();
  });

  it('installs a decoder from the stock', async () => {
    const before = await available();
    await goTo('/dcc-management');
    const drawer = await openDialog(
      '//main//tr[contains(., "Digital locomotive")]//button[starts-with(@aria-label, "Install decoder")]',
      'Install decoder'
    );
    await pick('decoder-model', decoder.productCode);
    await $('#decoder-address').setValue('4711');
    await press(buttonIn(drawer, 'Save'));
    await drawer.waitForExist({ reverse: true });

    const row = $('//main//tr[contains(., "Digital locomotive")]');
    await expect(row.$('./td[1]')).toHaveText('4711');
    expect(await available()).toBe(before - 1);

    await browser.refresh();
    await expect(row.$('./td[1]')).toHaveText('4711');
  });

  it('removes the address and keeps the decoder', async () => {
    const before = await available();
    const row = $('//main//tr[contains(., "Digital locomotive")]');
    const drawer = await openDialog(
      '//main//button[starts-with(@aria-label, "Edit address or decoder: 4711")]',
      'Edit address or decoder'
    );
    // Typed, as clearing the field from the driver doesn't tell the form
    await $('#decoder-address').click();
    await browser.keys('End');
    for (const _digit of '4711') await browser.keys('Backspace');
    await expect($('#decoder-address')).toHaveValue('');
    await press(buttonIn(drawer, 'Save'));
    await drawer.waitForExist({ reverse: true });

    await browser.refresh();
    await expect(row.$('.//button[starts-with(@aria-label, "Set address")]')).toBeDisplayed();
    await expect(row).toHaveText(expect.stringContaining(decoder.productCode));
    expect(await available()).toBe(before);
  });

  it('adds, buys and installs a decoder that is not in the list', async () => {
    await addLocomotive({
      productCode: 'E2E-OWN',
      description: 'Locomotive with an own decoder',
      roadNumber: 'E2E 302',
      control: 'DCC_READY',
      dccInterface: 'PLUX_16'
    });
    await browser.refresh();
    const drawer = await openDialog(
      '//main//tr[contains(., "Locomotive with an own decoder")]//button[starts-with(@aria-label, "Install decoder")]',
      'Install decoder'
    );
    await $('#decoder-address').setValue('4712');

    const form = await openDialog('//button[@aria-label="Add decoder"]', 'Add decoder');
    await pick('decoder-form-manufacturer', 'ZIMO');
    await $('#decoder-form-code').setValue('E2E-MS');
    // The interface is already that of the vehicle
    await press(buttonIn(form, 'Save'));

    const purchase = dialog('Record purchase');
    await purchase.waitForExist();
    await fill({ '#decoder-purchase-price': '95.00' });
    await press(buttonIn(purchase, 'Add purchase'));
    await purchase.waitForExist({ reverse: true });

    await expect($('#decoder-address')).toHaveValue('4712');
    await expect($('#decoder-model')).toHaveElementProperty(
      'textContent',
      expect.stringContaining('ZIMO E2E-MS')
    );
    await press(buttonIn(drawer, 'Save'));
    await drawer.waitForExist({ reverse: true });
    const row = $('//main//tr[contains(., "Locomotive with an own decoder")]');
    await expect(row.$('./td[1]')).toHaveText('4712');
    await expect(row).toHaveText(expect.stringContaining('ZIMO E2E-MS'));
  });
});

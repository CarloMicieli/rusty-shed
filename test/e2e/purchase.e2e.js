import { $, browser, expect } from '@wdio/globals';
import { buttonIn, dialog, goTo, invoke, pick, press, select, startApp } from './support.js';

/** What can be bought. The other tests count spare parts, so there are none here. */
async function addProducts() {
  await startApp();
  const [manufacturer] = await invoke('get_manufacturers');
  await invoke('create_seller', { payload: { name: 'E2E Fair', sellerType: 'SHOP' } });
  await invoke('create_publication', {
    input: {
      publication: {
        language: 'en',
        pages: null,
        coverPrice: null,
        description: { lang: 'en', value: '' },
        details: {
          type: 'BOOK',
          title: 'E2E Steam',
          authors: ['A. Author'],
          publisher: 'Rail Press',
          isbn: null,
          edition: null
        }
      },
      ownership: null
    }
  });
  await browser.refresh();
  const [decoder] = await invoke('get_decoders');
  return { manufacturer: manufacturer.name, decoder: decoder.productCode };
}

describe('Mixed purchase', () => {
  let manufacturer;
  let decoder;

  before(async () => {
    ({ manufacturer, decoder } = await addProducts());
  });

  it('records products of different kinds from the home page', async () => {
    await press($('(//main//button[normalize-space()="Add purchase"])[1]'));
    const drawer = dialog('Add purchase');
    await pick('purchase-seller', 'E2E Fair');
    await select('purchase-scale', 'H0 (1:87)');
    await select('purchase-power-method', 'DC');

    await pick('purchase-item-1-manufacturer', manufacturer);
    await $('#purchase-item-1-product-code').setValue('E2E-194');
    await $('#purchase-item-1-description').setValue('Mixed locomotive');
    await select('purchase-item-1-category', 'Locomotives');
    await press(drawer.$('.//button[normalize-space()="IV"]'));
    await $('#purchase-item-1-price').setValue('100.00');
    await press(drawer.$('.//button[starts-with(normalize-space(), "More details")]'));
    await select('purchase-item-1-purchase-condition', 'Pre-owned');
    await $('#purchase-item-1-notes').setValue('One buffer is missing');

    await press(buttonIn(drawer, 'Add another item'));
    await select('purchase-item-2-kind', 'Publication');
    await pick('purchase-item-2-product', 'E2E Steam');
    await $('#purchase-item-2-price').setValue('15.00');

    await press(buttonIn(drawer, 'Add another item'));
    await select('purchase-item-3-kind', 'Decoder');
    await pick('purchase-item-3-product', decoder);
    await $('#purchase-item-3-quantity').setValue('2');
    await $('#purchase-item-3-price').setValue('8.00');

    await press(buttonIn(drawer, 'Save purchase'));
    await drawer.waitForExist({ reverse: true });
  });

  it('adds each product to its own page', async () => {
    const collection = await invoke('get_collection', { lang: 'en' });
    const model = collection.items.find(
      ({ railwayModel }) => railwayModel.productCode === 'E2E-194'
    );
    expect(model).toMatchObject({
      purchaseCondition: 'PRE_OWNED',
      notes: 'One buffer is missing'
    });
    const publications = await invoke('get_publications', { lang: 'en' });
    const book = publications.find(({ publication }) => publication.details.title === 'E2E Steam');
    expect(book.ownership.status).toBe('OWNED');
    expect(book.purchase).toMatchObject({ price: { amount: 1500 }, sellerName: 'E2E Fair' });

    await goTo('/finance');
    await expect($('main')).toHaveText(expect.stringContaining('Publications €15.00'));
    await expect($('main')).toHaveText(expect.stringContaining('Decoders €16.00'));
  });

  it('converts what was paid in another currency', async () => {
    // The menu has no link to the home page
    await browser.execute(() => window.location.assign('/'));
    await press($('(//main//button[normalize-space()="Add purchase"])[1]'));
    const drawer = dialog('Add purchase');
    await pick('purchase-seller', 'E2E Fair');
    await select('purchase-item-1-kind', 'Decoder');
    await pick('purchase-item-1-product', decoder);
    await $('#purchase-item-1-price').setValue('20.00');

    // Without an exchange rate nothing is saved, and the form stays as it is
    await select('purchase-currency', 'GBP (£)');
    await press(buttonIn(drawer, 'Save purchase'));
    await expect(drawer).toHaveText(expect.stringContaining('There is no exchange rate'));
    expect(await invoke('get_decoder_purchases')).toHaveLength(1);

    await select('purchase-currency', 'USD ($)');
    await press(buttonIn(drawer, 'Save purchase'));
    await drawer.waitForExist({ reverse: true });
    const purchases = await invoke('get_decoder_purchases');
    expect(purchases.map(({ unitPrice }) => unitPrice)).toContainEqual({
      amount: 2000,
      currency: 'USD'
    });

    await goTo('/finance');
    await expect($('main')).toHaveText(expect.stringContaining('Decoders €26.00'));
  });

  it('adds a seller without the mouse, and keeps the purchase', async () => {
    await browser.execute(() => window.location.assign('/'));
    await press($('(//main//button[normalize-space()="Add purchase"])[1]'));
    const drawer = dialog('Add purchase');
    await select('purchase-item-1-kind', 'Decoder');
    await $('#purchase-item-1-price').setValue('20.00');

    const open = drawer.$('.//button[@aria-label="Add seller"]');
    await press(open);
    const panel = dialog('Add seller');
    const name = $('#quick-add-name');
    await browser.waitUntil(() => name.isFocused(), {
      timeoutMsg: 'The focus did not go to the name'
    });
    // More times than there are controls: the focus stays in the panel
    const isInside = () =>
      browser.execute(() =>
        Boolean(
          document.activeElement?.closest('[role="dialog"]')?.querySelector('#quick-add-name')
        )
      );
    for (let i = 0; i < 8; i++) {
      await browser.keys('Tab');
      expect(await isInside()).toBe(true);
    }

    await name.setValue('E2E Club');
    await browser.keys('Escape');
    await press($('//*[@role="alertdialog"]//button[normalize-space()="Keep editing"]'));
    await expect(name).toHaveValue('E2E Club');

    await name.click();
    await browser.keys('Enter');
    await panel.waitForExist({ reverse: true });
    await expect($('#purchase-seller')).toHaveElementProperty(
      'textContent',
      expect.stringContaining('E2E Club')
    );
    await expect($('#purchase-item-1-price')).toHaveValue('20.00');

    await browser.keys('Escape');
    await press($('//*[@role="alertdialog"]//button[normalize-space()="Discard"]'));
    await drawer.waitForExist({ reverse: true });
  });
});

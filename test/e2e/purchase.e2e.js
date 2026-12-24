import { $, browser, expect } from '@wdio/globals';
import { buttonIn, dialog, goTo, invoke, pick, press, pressUntil, startApp } from './support.js';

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

/** Picks from a list without a search */
async function select(id, label) {
  const option = `//*[@role="option"][normalize-space()="${label}"]`;
  await pressUntil(`#${id}`, () => $(option).isExisting());
  await pressUntil(option, async () => !(await $(option).isExisting()));
}

describe('Mixed purchase', () => {
  let manufacturer;
  let decoder;

  before(async () => {
    ({ manufacturer, decoder } = await addProducts());
  });

  it('records products of different kinds from the home page', async () => {
    await press($('//main//button[normalize-space()="Add purchase"]'));
    const drawer = dialog('Add purchase');
    await pick('purchase-seller', 'E2E Fair');
    await select('purchase-scale', 'H0 (1:87)');
    await select('purchase-power-method', 'DC');

    await pick('purchase-item-1-manufacturer', manufacturer);
    await $('#purchase-item-1-product-code').setValue('E2E-194');
    await $('#purchase-item-1-description').setValue('Mixed locomotive');
    await select('purchase-item-1-category', 'Locomotives');
    await press(
      drawer.$(
        './/button[@aria-describedby="epoch-tooltip-iv"][@type="button"][normalize-space()="IV"]'
      )
    );
    await $('#purchase-item-1-price').setValue('100.00');

    await press(buttonIn(drawer, 'Add Another Item'));
    await select('purchase-item-2-kind', 'Publication');
    await pick('purchase-item-2-product', 'E2E Steam');
    await $('#purchase-item-2-price').setValue('15.00');

    await press(buttonIn(drawer, 'Add Another Item'));
    await select('purchase-item-3-kind', 'Decoder');
    await pick('purchase-item-3-product', decoder);
    await $('#purchase-item-3-quantity').setValue('2');
    await $('#purchase-item-3-price').setValue('8.00');

    await press(buttonIn(drawer, 'Save purchase'));
    await drawer.waitForExist({ reverse: true });
  });

  it('adds each product to its own page', async () => {
    const collection = await invoke('get_collection', { lang: 'en' });
    expect(
      collection.items.some(({ railwayModel }) => railwayModel.productCode === 'E2E-194')
    ).toBe(true);
    const publications = await invoke('get_publications');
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
    await press($('//main//button[normalize-space()="Add purchase"]'));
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
});

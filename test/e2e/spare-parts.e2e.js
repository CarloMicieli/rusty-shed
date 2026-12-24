import { $, browser, expect } from '@wdio/globals';
import { buttonIn, dialog, goTo, invoke, pick, press, startApp, today } from './support.js';

/** A locomotive in the collection, with its maintenance card */
async function addVehicle() {
  await startApp();
  const [manufacturer] = await invoke('get_manufacturers');
  const prototypes = await invoke('get_prototypes', { lang: 'en' });
  const locomotive = prototypes.find(({ category }) => category === 'LOCOMOTIVE');
  const railwayModelId = await invoke('create_railway_model', {
    args: {
      manufacturerId: manufacturer.id,
      productCode: 'E2E-1',
      description: { en: 'Test locomotive' },
      powerMethod: 'DC',
      scale: 'H0',
      epoch: 'IV',
      category: 'LOCOMOTIVES',
      rollingStocks: [{ prototype: { kind: 'existing', id: locomotive.id }, roadNumber: 'E2E 001' }]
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
  // Other tests may have bought models before
  const item = collection.items.find(
    ({ railwayModel }) => railwayModel.railwayModelId === railwayModelId
  );
  await invoke('add_maintenance_card', {
    ownedRollingStockId: item.rollingStocks[0].id
  });
  await invoke('create_seller', { payload: { name: 'E2E Shop', sellerType: 'SHOP' } });
  await browser.refresh();
  return manufacturer.name;
}

async function expectStock(pieces) {
  const row = $('//tr[.//th//button[normalize-space()="Close couplers"]]');
  await expect(row.$('./td[3]')).toHaveText(String(pieces));
}

describe('Spare parts', () => {
  let manufacturer;

  before(async () => {
    manufacturer = await addVehicle();
  });

  it('counts the pieces of a purchase', async () => {
    await goTo('/spare-parts');
    await press($('//main//button[normalize-space()="New product"]'));
    const product = dialog('New product');
    await $('#spare-product-name').setValue('Close couplers');
    await pick('spare-product-manufacturer', manufacturer);
    await $('#spare-product-package-size').setValue('50');
    await press(buttonIn(product, 'Save'));
    await expectStock(0);

    await press($('//main//button[normalize-space()="Add Purchase"]'));
    const purchase = dialog('Add spare parts purchase');
    await pick('spare-purchase-product', 'Close couplers');
    await $('#spare-purchase-quantity').setValue('2');
    await $('#spare-purchase-price').setValue('8.00');
    await pick('spare-purchase-seller', 'E2E Shop');
    await expect(purchase).toHaveText(expect.stringContaining('€16.00'));
    await press(buttonIn(purchase, 'Add Purchase'));
    await expectStock(100);
  });

  async function replaceCouplers(pieces) {
    await goTo('/maintenance');
    await press($('main button[aria-label="Log service"]'));
    await pick('loco-select', 'E2E 001');
    await $('#maintenance-type').selectByAttribute('value', 'COUPLER_CHANGE');
    await pick('spare-product', 'Close couplers');
    await $('#spare-pieces').setValue(String(pieces));
  }

  it('takes the pieces used by a service out of the stock', async () => {
    await replaceCouplers(4);
    await press($('//button[normalize-space()="Log Event"]'));
    await $('#loco-select').waitForExist({ reverse: true });
    await goTo('/spare-parts');
    await expectStock(96);
  });

  it('refuses a service that needs more pieces than there are', async () => {
    await replaceCouplers(97);
    await expect($('#spare-pieces-error')).toHaveText(
      'Not enough in stock: 96 available, 1 more needed'
    );
    await expect($('//button[normalize-space()="Log Event"]')).toBeDisabled();
    await browser.refresh();
    await goTo('/spare-parts');
    await expectStock(96);
  });

  it('counts the purchase among the spending', async () => {
    await goTo('/finance');
    await expect($('main')).toHaveText(expect.stringContaining('Spare parts €16.00'));
  });
});

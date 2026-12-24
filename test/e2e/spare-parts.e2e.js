import { $, browser, expect } from '@wdio/globals';

/** Calls a backend command, for the data the test needs but is not about */
async function invoke(command, args = {}) {
  const answer = await browser.executeAsync(
    (name, input, done) => {
      window.__TAURI_INTERNALS__.invoke(name, input).then(
        (value) => done({ value }),
        (error) => done({ error: JSON.stringify(error) })
      );
    },
    command,
    args
  );
  if (answer.error) throw new Error(`${command}: ${answer.error}`);
  return answer.value;
}

function today() {
  const now = new Date();
  const pad = (value) => String(value).padStart(2, '0');
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

/** A locomotive in an empty collection, with its maintenance card */
async function addVehicle() {
  await browser.waitUntil(
    () => browser.execute(() => typeof window.__TAURI_INTERNALS__?.invoke === 'function'),
    { timeout: 120_000, timeoutMsg: 'The Tauri bridge did not become ready' }
  );
  await invoke('update_settings', {
    input: { language: 'en', currency: 'EUR', hasCompletedOnboarding: true }
  });
  await invoke('init_database');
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
  await invoke('add_maintenance_card', {
    ownedRollingStockId: collection.items[0].rollingStocks[0].id
  });
  await invoke('create_seller', { payload: { name: 'E2E Shop', sellerType: 'SHOP' } });
  await browser.refresh();
  return manufacturer.name;
}

const dialog = (title) =>
  $(`//*[@role="dialog"][@aria-labelledby=//h2[normalize-space()="${title}"]/@id]`);
const buttonIn = (parent, name) => parent.$(`.//button[normalize-space()="${name}"]`);

async function goTo(path) {
  await $(`nav a[href="${path}"]`).click();
}

/** Opens a searchable list and picks an option by the start of its label */
async function pick(id, label) {
  await $(`#${id}`).click();
  const popover = await $('[data-popover-content]');
  await popover.$('input').setValue(label);
  await popover.$(`.//button[starts-with(normalize-space(), "${label}")]`).click();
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
    await $('//main//button[normalize-space()="New product"]').click();
    const product = dialog('New product');
    await $('#spare-product-name').setValue('Close couplers');
    await pick('spare-product-manufacturer', manufacturer);
    await $('#spare-product-package-size').setValue('50');
    await buttonIn(product, 'Save').click();
    await expectStock(0);

    await $('//main//button[normalize-space()="Add Purchase"]').click();
    const purchase = dialog('Add spare parts purchase');
    await pick('spare-purchase-product', 'Close couplers');
    await $('#spare-purchase-quantity').setValue('2');
    await $('#spare-purchase-price').setValue('8.00');
    await pick('spare-purchase-seller', 'E2E Shop');
    await expect(purchase).toHaveText(expect.stringContaining('€16.00'));
    await buttonIn(purchase, 'Add Purchase').click();
    await expectStock(100);
  });

  async function replaceCouplers(pieces) {
    await goTo('/maintenance');
    await $('main button[aria-label="Log service"]').click();
    await $('#loco-select').waitForClickable();
    await $('#loco-select').click();
    await $('//*[@data-popover-content]//button[contains(., "E2E 001")]').click();
    await $('#maintenance-type').selectByAttribute('value', 'COUPLER_CHANGE');
    await pick('spare-product', 'Close couplers');
    await $('#spare-pieces').setValue(String(pieces));
  }

  it('takes the pieces used by a service out of the stock', async () => {
    await replaceCouplers(4);
    await $('//button[normalize-space()="Log Event"]').click();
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

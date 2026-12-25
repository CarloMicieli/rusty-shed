import { $, browser, expect } from '@wdio/globals';
import {
  addLocomotive,
  buttonIn,
  openDialog,
  goTo,
  press,
  pressUntil,
  startApp
} from './support.js';

// The card of the model has notes of its own
const notes = '//main//span[normalize-space(text())="Notes"]/following-sibling::';

describe('Collection', () => {
  before(async () => {
    await startApp();
    await addLocomotive({
      productCode: 'E2E-COLL',
      description: 'Collected locomotive',
      roadNumber: 'E2E 101'
    });
    await browser.refresh();
  });

  it('opens a model from the dropdown of the search bar', async () => {
    await $('header input[type="text"]').setValue('Collected locomotive');
    await press($('//header//button[contains(., "Collected locomotive")]'));
    await expect($('main h1')).toHaveProperty(
      'textContent',
      expect.stringContaining('Collected locomotive')
    );
  });

  it('finds a model and opens its page', async () => {
    await goTo('/collection');
    await $('main input[type="search"]').setValue('E2E-COLL');
    const panel = $('main aside');
    await press($('//main//tr//button[contains(., "Collected locomotive")]'));
    await expect(panel).toHaveText(expect.stringContaining('Collected locomotive'));
    await pressUntil('//main//aside//button[normalize-space()="Open model"]', async () =>
      /^\/collection\/.+/.test(new URL(await browser.getUrl()).pathname)
    );
    await expect($('main h1')).toHaveProperty(
      'textContent',
      expect.stringContaining('Collected locomotive')
    );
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

  it('sells the model', async () => {
    const sale = await openDialog('//main//button[normalize-space()="Sell Item"]', 'Sell Item');
    await sale.$('input[aria-label="Sale Price"]').setValue('75.00');
    await press(buttonIn(sale, 'Confirm Sale'));
    await sale.waitForExist({ reverse: true });

    await browser.refresh();
    await expect($('main')).toHaveText(expect.stringContaining('€75.00'));
    await expect($('//main//*[normalize-space(text())="Sold"]')).toBeExisting();
    await expect($('//main//button[normalize-space()="Sell Item"]')).not.toBeExisting();
  });
});

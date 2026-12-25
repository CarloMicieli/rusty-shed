import { $, browser, expect } from '@wdio/globals';
import { buttonIn, confirm, goTo, press, pressUntil, startApp } from './support.js';

const form = '//*[@role="dialog"][.//*[@id="quick-add-name"]]';
const row = (name) => `//main//table//tr[.//p[normalize-space()="${name}"]]`;

/** Writes the name in the form that a button opens, and saves it */
async function saveName(button, name, submit) {
  await pressUntil(button, () => $('#quick-add-name').isExisting());
  await $('#quick-add-name').setValue(name);
  await press(buttonIn($(form), submit));
  await $(form).waitForExist({ reverse: true });
}

describe('Library', () => {
  before(async () => {
    await startApp();
    await browser.refresh();
    await goTo('/settings');
  });

  for (const [tab, kind] of [
    ['Sellers', 'seller'],
    ['Manufacturers', 'manufacturer']
  ]) {
    it(`creates, renames and deletes a ${kind}`, async () => {
      const created = `E2E New ${kind}`;
      const renamed = `E2E Renamed ${kind}`;
      await press($('//main//button[@role="tab"][normalize-space()="Library"]'));
      await press($(`//main//button[@role="tab"][normalize-space()="${tab}"]`));
      // There are more manufacturers than fit in a page
      await $('main input[type="search"]').setValue(kind);

      await saveName('//main//button[normalize-space()="Add New"]', created, 'Save');
      await expect($(row(created))).toBeExisting();

      await saveName(`//main//button[@aria-label="Edit ${created}"]`, renamed, 'Update');
      await expect($(row(renamed))).toBeExisting();
      await expect($(row(created))).not.toBeExisting();

      await pressUntil(`//main//button[@aria-label="Delete ${renamed}"]`, () =>
        $('[role="alertdialog"]').isExisting()
      );
      await confirm('Delete');
      await expect($(row(renamed))).not.toBeExisting();
    });
  }
});

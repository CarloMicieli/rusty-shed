import { $, browser, expect } from '@wdio/globals';
import {
  buttonIn,
  confirm,
  goTo,
  invoke,
  pick,
  press,
  pressUntil,
  select,
  navLink,
  startApp
} from './support.js';

const form = '//*[@role="dialog"][.//*[@id="quick-add-name"]]';
const row = (name) => `//main//table//tr[.//p[normalize-space()="${name}"]]`;

/** Fills in the form that a button opens, and saves it */
async function save(button, name, submit, country) {
  await pressUntil(button, () => $('#quick-add-name').isExisting());
  await $('#quick-add-name').setValue(name);
  if (country) await pick('quick-add-country', country);
  await press(buttonIn($(form), submit));
  await $(form).waitForExist({ reverse: true });
}

describe('Library', () => {
  before(async () => {
    await startApp();
    // The settings can't be saved without it
    await invoke('update_settings', { input: { favouriteScale: 'H0' } });
    await browser.refresh();
    await goTo('/settings');
  });

  it('shows a wrong website at its field', async () => {
    await press($('//main//button[@role="tab"][normalize-space()="Library"]'));
    await pressUntil('//main//button[normalize-space()="Add new"]', () =>
      $('#quick-add-name').isExisting()
    );
    await $('#quick-add-name').setValue('E2E Shop');
    await $('#quick-add-website').setValue('not a url');
    await press(buttonIn($(form), 'Save'));
    await expect($('#quick-add-website + #quick-add-website-error')).toHaveText('Invalid URL');
    await browser.refresh();
  });

  for (const [tab, kind] of [
    ['Sellers', 'seller'],
    ['Manufacturers', 'manufacturer'],
    ['Railway companies', 'railway company']
  ]) {
    it(`creates, renames and deletes a ${kind}`, async () => {
      const created = `E2E New ${kind}`;
      const renamed = `E2E Renamed ${kind}`;
      await press($('//main//button[@role="tab"][normalize-space()="Library"]'));
      await press($(`//main//button[@role="tab"][normalize-space()="${tab}"]`));
      // There are more manufacturers than fit in a page
      await $('main input[type="search"]').setValue(kind);

      await save('//main//button[normalize-space()="Add new"]', created, 'Save', 'Germany');
      await expect($(row(created))).toHaveElementProperty(
        'textContent',
        expect.stringContaining('DE')
      );

      await save(`${row(created)}//button[@aria-label="Edit ${created}"]`, renamed, 'Update');
      await expect($(row(renamed))).toBeExisting();
      await expect($(row(created))).not.toBeExisting();

      await pressUntil(`${row(renamed)}//button[@aria-label="Delete ${renamed}"]`, () =>
        $('[role="alertdialog"]').isExisting()
      );
      await confirm('Delete');
      await expect($(row(renamed))).not.toBeExisting();
    });
  }

  it('shows debug in the navigation once the developer mode is saved', async () => {
    const debug = () => $(navLink('/debug'));
    const toggleAndSave = async () => {
      await press($('//label[.//*[normalize-space(text())="Developer mode"]]'));
      await press($('//main//button[normalize-space()="Save"]'));
    };
    await press($('//main//button[@role="tab"][normalize-space()="Preferences"]'));
    await expect(debug()).not.toBeExisting();

    await toggleAndSave();
    await expect(debug()).toBeExisting();

    await toggleAndSave();
    await expect(debug()).not.toBeExisting();
  });

  it('asks before leaving the settings with changes', async () => {
    const path = async () => new URL(await browser.getUrl()).pathname;
    const leave = () => press($(navLink('/collection')));
    const answer = (name) =>
      press($(`//*[@role="alertdialog"]//button[normalize-space()="${name}"]`));
    await press($('//main//button[@role="tab"][normalize-space()="Preferences"]'));
    await select('length-unit', 'Imperial (in)');

    await leave();
    await answer('Keep editing');
    await $('[role="alertdialog"]').waitForExist({ reverse: true });
    expect(await path()).toBe('/settings');
    await expect($('#length-unit')).toHaveText('Imperial (in)');

    await leave();
    await answer('Save');
    await browser.waitUntil(async () => (await path()) === '/collection');
    expect(await invoke('get_settings')).toMatchObject({ measureUnit: 'Imperial' });
  });
});

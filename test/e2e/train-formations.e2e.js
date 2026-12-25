import { $, $$, browser, expect } from '@wdio/globals';
import {
  buttonIn,
  chooseAction,
  confirm,
  goTo,
  invoke,
  openDialog,
  press,
  startApp
} from './support.js';

const vehicles = '//main//ol/li';
const listed = '//main//table//*[contains(text(), "E2E Express")]';

/** The series of the vehicles, from the head of the train */
async function expectTrain(...series) {
  await expect($$(vehicles)).toBeElementsArrayOfSize(series.length);
  for (const [index, name] of series.entries()) {
    await expect($(`(${vehicles})[${index + 1}]`)).toHaveText(expect.stringContaining(name));
  }
}

describe('Train formations', () => {
  let first;
  let second;

  before(async () => {
    await startApp();
    const prototypes = await invoke('get_prototypes', { lang: 'en' });
    // Neither name is part of another, so that a search finds one vehicle
    [first, second] = prototypes
      .map(({ seriesCode }) => seriesCode)
      .filter((code, _, all) => all.filter((other) => other.includes(code)).length === 1);
    await browser.refresh();
  });

  it('creates a formation with two vehicles', async () => {
    await goTo('/train-formations');
    const drawer = await openDialog(
      '//main//button[contains(., "New Formation")]',
      'New Formation'
    );
    await $('#formation-name').setValue('E2E Express');
    await press(buttonIn(drawer, 'Save'));
    await expect($('//main//h1[normalize-space()="E2E Express"]')).toBeExisting();

    const picker = await openDialog(
      '//main//button[normalize-space()="Add vehicle"]',
      'Add vehicle'
    );
    for (const [index, series] of [first, second].entries()) {
      await picker.$('input[type="search"]').setValue(series);
      await press(picker.$(`.//li//button[.//span[normalize-space()="${series}"]]`));
      await expect($$(vehicles)).toBeElementsArrayOfSize(index + 1);
    }
    await press(buttonIn(picker, 'Done'));
    await picker.waitForExist({ reverse: true });
    await expectTrain(first, second);
  });

  it('keeps the new order of the vehicles', async () => {
    await chooseAction(
      `(${vehicles})[1]//button[starts-with(@aria-label, "More actions")]`,
      'Move back'
    );
    await expectTrain(second, first);
    await browser.refresh();
    await expectTrain(second, first);
  });

  it('deletes the formation', async () => {
    await goTo('/train-formations');
    await expect($(listed)).toBeExisting();
    await chooseAction(
      '//main//button[@aria-label="More actions: E2E Express"]',
      'Delete Formation'
    );
    await confirm('Delete');
    await expect($(listed)).not.toBeExisting();
    const formations = await invoke('get_train_formations');
    expect(formations.map(({ name }) => name)).not.toContain('E2E Express');

    // The page of the deleted formation
    await browser.back();
    await expect($('//main//h3[normalize-space()="Train formation not found"]')).toBeExisting();
    await press($('//main//button[normalize-space()="All train formations"]'));
    await expect($('//main//h1[normalize-space()="Train Formations"]')).toBeExisting();
  });
});

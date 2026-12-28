import { $, $$, browser, expect } from '@wdio/globals';
import {
  addLocomotive,
  buttonIn,
  chooseAction,
  confirm,
  goTo,
  invoke,
  openDialog,
  press,
  startApp,
  today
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

  it('marks a substitute until the place accepts its family', async () => {
    const lang = 'en';
    const [company] = await invoke('get_railway_companies');
    const addSeries = (name) =>
      invoke('create_prototype', {
        args: {
          railwayCompanyId: company.id,
          category: 'LOCOMOTIVE',
          seriesCode: 'E2E 900',
          familyCode: 'E2E 900',
          rollingStockType: 'ELECTRIC_LOCOMOTIVE',
          isMotorized: true,
          defaultIsDummy: false,
          texts: { seriesLabel: { en: name } }
        },
        lang
      });
    const wanted = await addSeries('First series');
    const owned = await addSeries('Second series');
    const { item } = await addLocomotive({
      productCode: 'E2E-900',
      description: 'E2E second series',
      prototype: { kind: 'existing', id: owned.id }
    });
    const formation = await invoke('create_train_formation', {
      args: { name: 'E2E Substitute', route: {} }
    });
    await invoke('add_formation_element', {
      formationId: formation.id,
      args: { prototype_id: wanted.id },
      lang
    });
    await goTo('/train-formations');
    await press($('//main//table//a[normalize-space()="E2E Substitute"]'));

    const drawer = await openDialog(
      '//main//button[starts-with(@aria-label, "Assign a model")]',
      'Assign a model'
    );
    await press(drawer.$('.//li//button[contains(., "E2E second series")]'));
    await drawer.waitForExist({ reverse: true });
    const mark = $(`${vehicles}//button[starts-with(@aria-label, "Substitute")]`);
    await expect(mark).toHaveAttribute('aria-label', expect.stringContaining('Second series'));

    await chooseAction(
      `${vehicles}//button[starts-with(@aria-label, "More actions")]`,
      'Accept the whole family E2E 900'
    );
    await expect(mark).not.toBeExisting();
    await expect($(vehicles)).toHaveText(expect.stringContaining('Any of the family E2E 900'));

    // The other tests count what is in the collection
    await invoke('delete_train_formation', { id: formation.id });
    await invoke('remove_collection_item', {
      args: { collectionItemId: item.id, removedDate: today() }
    });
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

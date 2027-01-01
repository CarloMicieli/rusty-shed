import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { focusFirstField } from '#lib/utils/first-field.ts';

const field = (id: string) => document.getElementById(id) as HTMLInputElement;
/** Lets the changes of the page be noticed */
const settle = () => new Promise((resolve) => setTimeout(resolve));

describe('focusFirstField', () => {
  let stop = () => {};

  beforeEach(() => {
    document.body.innerHTML = `
      <button id="close">Close</button>
      <form id="form"><input id="list" disabled /><input id="code" /></form>`;
    field('close').focus();
    stop = focusFirstField(field('form'));
  });
  afterEach(() => {
    stop();
    document.body.innerHTML = '';
  });

  it('goes back to the first field once it is enabled', async () => {
    expect(field('code')).toHaveFocus();
    field('list').disabled = false;
    await settle();
    expect(field('list')).toHaveFocus();
  });

  it('stays where the user has started to type', async () => {
    field('code').dispatchEvent(new KeyboardEvent('keydown', { key: 'a', bubbles: true }));
    field('list').disabled = false;
    await settle();
    expect(field('code')).toHaveFocus();
  });

  it('stays where the user has clicked', async () => {
    field('close').dispatchEvent(new Event('pointerdown', { bubbles: true }));
    field('close').focus();
    field('list').disabled = false;
    await settle();
    expect(field('close')).toHaveFocus();
  });

  it('starts again when the fields are replaced', async () => {
    field('form').innerHTML = '<input id="other" />';
    await settle();
    expect(field('other')).toHaveFocus();
  });
});

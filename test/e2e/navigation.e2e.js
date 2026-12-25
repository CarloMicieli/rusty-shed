import { $, browser, expect } from '@wdio/globals';
import { goTo, startApp } from './support.js';

/** Whether a link is inside the visible part of the list of the sidebar, which scrolls */
const isInView = (path) =>
  browser.execute((href) => {
    const link = document.querySelector(`nav ul a[href="${href}"]`);
    const list = link.closest('ul').parentElement.getBoundingClientRect();
    const { top, bottom } = link.getBoundingClientRect();
    return top >= list.top && bottom <= list.bottom;
  }, path);

describe('Navigation', () => {
  before(async () => {
    await startApp();
  });

  it('shows the open page in the sidebar when it is reached without it', async () => {
    await goTo('/finance');
    await goTo('/dashboard');
    await browser.waitUntil(() => isInView('/dashboard'));
    expect(await isInView('/finance')).toBe(false);

    await browser.back();
    await expect($('nav ul a[href="/finance"][aria-current="page"]')).toBeExisting();
    await browser.waitUntil(() => isInView('/finance'));
  });
});

import { $, browser, expect } from '@wdio/globals';
import { addLocomotive, goTo, press, pressUntil, startApp } from './support.js';

/** Where the crop frame and the picture are, in pixels of the crop area */
const measure = () =>
  browser.execute(() => {
    const area = document.querySelector('cropper-canvas').getBoundingClientRect();
    const box = (selector) => {
      const { left, top, width, height } = document.querySelector(selector).getBoundingClientRect();
      return { x: left - area.left, y: top - area.top, width, height };
    };
    return {
      area: { width: area.width, height: area.height },
      frame: box('cropper-selection'),
      image: box('cropper-image')
    };
  });

/** Drags a handle of the crop frame, or the frame itself */
async function drag(action, x, y) {
  const from = await browser.execute((name) => {
    const handle = document.querySelector(`cropper-selection cropper-handle[action="${name}"]`);
    const { left, top, width, height } = handle.getBoundingClientRect();
    return { x: Math.round(left + width / 2), y: Math.round(top + height / 2) };
  }, action);
  await browser
    .action('pointer')
    .move(from)
    .down()
    .move({ x: from.x + x, y: from.y + y, duration: 100 })
    .up()
    .perform();
}

describe('Images', () => {
  before(async () => {
    await startApp();
    const { item } = await addLocomotive({
      productCode: 'E2E-IMG',
      description: 'Photographed locomotive',
      roadNumber: 'E2E 647'
    });
    const path = `/collection/${item.id.split(':').pop()}`;
    // The page has loaded the collection before the model was added to it
    await browser.refresh();
    await goTo('/depot');
    await pressUntil(
      `main a[href$="${path}"]`,
      async () => new URL(await browser.getUrl()).pathname === path
    );
  });

  it('crops a photo with the chosen ratio', async () => {
    await $('main .hero-section').waitForExist();
    await browser.execute(async () => {
      const canvas = Object.assign(document.createElement('canvas'), { width: 800, height: 600 });
      canvas.getContext('2d').fillRect(0, 0, 800, 600);
      const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/png'));
      const data = new DataTransfer();
      data.items.add(new File([blob], 'photo.png', { type: 'image/png' }));
      document
        .querySelector('main .hero-section')
        .dispatchEvent(new DragEvent('drop', { dataTransfer: data, cancelable: true }));
    });
    await $('button=Apply crop').waitForEnabled();
    const ratioOf = async () => {
      const { frame } = await measure();
      return frame.width / frame.height;
    };
    const choose = async (name, ratio) => {
      await press($(`//*[@role="dialog"]//button[starts-with(normalize-space(), "${name}")]`));
      await browser.waitUntil(async () => Math.abs((await ratioOf()) - ratio) < 0.05, {
        timeoutMsg: `The frame did not become ${name}`
      });
    };
    await choose('16:9', 16 / 9);
    await choose('Train/Wide', 3);

    // The handle in the corner resizes the frame and keeps its shape
    const before = (await measure()).frame;
    await drag('se-resize', -90, -30);
    const resized = (await measure()).frame;
    expect(resized.width).toBeLessThan(before.width - 30);
    expect(Math.abs(resized.width / resized.height - 3)).toBeLessThan(0.05);

    // The frame can be moved
    await drag('move', 20, 20);
    const moved = (await measure()).frame;
    expect(moved.y).toBeGreaterThan(resized.y + 10);
    expect(Math.abs(moved.width - resized.width)).toBeLessThan(2);

    // Free of the ratio, one side moves alone
    await choose('Free', 3);
    await drag('s-resize', 0, 40);
    expect((await measure()).frame.height).toBeGreaterThan(moved.height + 20);

    await choose('Train/Wide', 3);
    await press($('button=Apply crop'));
    await $('cropper-canvas').waitForExist({ reverse: true });

    // What is stored has the chosen shape
    const photo = $('main .hero-section img.object-contain');
    await photo.waitForExist();
    await browser.waitUntil(async () => (await photo.getProperty('naturalWidth')) > 0);
    const size = [
      await photo.getProperty('naturalWidth'),
      await photo.getProperty('naturalHeight')
    ];
    expect(Math.abs(size[0] / size[1] - 3)).toBeLessThan(0.05);
  });
});

import { describe, expect, it } from 'vitest';
import { renderMarkdown } from '#lib/utils/markdown.ts';

/** The page that a text gives */
function page(text: string): HTMLElement {
  const element = document.createElement('div');
  element.innerHTML = renderMarkdown(text);
  return element;
}

describe('renderMarkdown', () => {
  it('renders the formatting of the editor', () => {
    const text =
      '# Title\n\n**bold** *italic* ~~old~~ `code`\n\n- one\n- **two**\n\n1. first\n\n> quote';
    const element = page(text);
    for (const [selector, content] of [
      ['h1', 'Title'],
      ['strong', 'bold'],
      ['em', 'italic'],
      ['del', 'old'],
      ['code', 'code'],
      ['ul li:first-child', 'one'],
      ['ul li strong', 'two'],
      ['ol li', 'first'],
      ['blockquote', 'quote']
    ]) {
      expect(element.querySelector(selector)?.textContent?.trim(), selector).toBe(content);
    }
  });

  it.each([
    '<img src=x onerror=alert(1)>',
    'before <img src=x onerror=alert(1)> after',
    '<style>body{display:none}</style>',
    '<script>alert(1)</script>',
    '<div style="position:fixed">over the app</div>',
    '<!-- comment -->',
    '- <b onclick="alert(1)">item</b>'
  ])('shows HTML as text: %s', (text) => {
    const element = page(text);
    expect(element.querySelector('img, style, script, div, b, [onclick]')).toBeNull();
    expect(element.textContent?.trim()).toBe(text.replace(/^- /, ''));
  });

  it.each([
    'a <pre> <svg/onload=alert(1)>',
    'a <script> <img/src=x/onerror=alert(1)>',
    '<pre>\n<svg/onload=alert(1)>\n</pre>',
    '**a <style> <svg/onload=alert(1)>**'
  ])('escapes what follows a raw tag: %s', (text) => {
    expect(page(text).querySelector('svg, img, script, style, pre')).toBeNull();
  });

  it.each([
    ['[text](https://example.com/a?b=1&c=2)', 'https://example.com/a?b=1&c=2'],
    ['[text](http://example.com)', 'http://example.com'],
    ['[text](mailto:info@example.com)', 'mailto:info@example.com'],
    ['<https://example.com>', 'https://example.com'],
    ['https://example.com', 'https://example.com']
  ])('keeps a safe link: %s', (text, href) => {
    expect(page(text).querySelector('a')?.getAttribute('href')).toBe(href);
  });

  it.each([
    '[text](javascript:alert(1))',
    '[text](JaVaScRiPt:alert(1))',
    '[text](javascript&colon;alert(1))',
    '[text](<java\tscript:alert(1)>)',
    '[text](data:text/html,hello)',
    '[text](file:///etc/passwd)',
    '[text](/settings)',
    '[text][ref]\n\n[ref]: javascript:alert(1)'
  ])('shows only the text of any other link: %s', (text) => {
    const element = page(text);
    expect(element.querySelector('a')).toBeNull();
    expect(element.textContent?.trim()).toBe('text');
  });

  it('does not let a link or its title add attributes', () => {
    const link = page('[text](https://example.com/"onclick="x "a\\" onclick=\\"x")').querySelector(
      'a'
    );
    expect(link?.hasAttribute('onclick') ?? false).toBe(false);
  });

  it('shows the description of an image instead of loading it', () => {
    const element = page('![A <b>station</b>](https://example.com/a.png)');
    expect(element.querySelector('img, b')).toBeNull();
    expect(element.textContent).toContain('station');
  });

  it('shows special characters as they were typed', () => {
    expect(page('Fleischmann & Co. "H0" 1 < 2, it\'s &copy; 2026').textContent?.trim()).toBe(
      'Fleischmann & Co. "H0" 1 < 2, it\'s © 2026'
    );
    expect(page('`<b> & </b>`').querySelector('code')?.textContent).toBe('<b> & </b>');
  });
});

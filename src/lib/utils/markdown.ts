import { Marked, type Tokens } from 'marked';

/** The links that a text can have. The others, relative ones included, are shown as plain text. */
const LINK_PROTOCOLS = ['https:', 'http:', 'mailto:'];

const ENTITIES: Record<string, string> = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;'
};

function escapeHtml(text: string): string {
  // An entity that is already there, such as `&copy;`, is left as it is
  return text.replace(/[<>"']|&(?!#?\w+;)/g, (character) => ENTITIES[character]);
}

function isSafeLink(href: string): boolean {
  try {
    return LINK_PROTOCOLS.includes(new URL(href).protocol);
  } catch {
    return false;
  }
}

const markdown = new Marked({
  renderer: {
    /** HTML is not a format of the editor: it is shown as it was typed */
    html({ text }: Tokens.HTML | Tokens.Tag) {
      return escapeHtml(text);
    },
    /** By default, a text after a tag such as `<pre>` is taken for HTML and not escaped */
    text(token: Tokens.Text | Tokens.Escape) {
      return 'tokens' in token && token.tokens
        ? this.parser.parseInline(token.tokens)
        : escapeHtml(token.text);
    },
    link({ href, tokens }: Tokens.Link) {
      // `false` leaves it to the default renderer
      return isSafeLink(href) ? false : this.parser.parseInline(tokens);
    },
    /** The editor has no images, and one could be loaded from anywhere */
    image({ text }: Tokens.Image) {
      return escapeHtml(text);
    }
  }
});

/**
 * The HTML of a Markdown text, safe for `{@html}`: whatever is in the text, which may come from
 * someone else's archive, only its formatting gets to the page.
 */
export function renderMarkdown(text: string): string {
  return markdown.parse(text, { async: false });
}

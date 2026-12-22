<script lang="ts">
  import type { Language } from '$lib/bindings';
  import * as m from '$lib/paraglide/messages.js';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import { languageName } from '$lib/utils/localized-text';

  interface Props {
    /** The language the text is really in */
    lang: Language;
  }

  const { lang }: Props = $props();
</script>

{#if lang !== getLocale()}
  <span
    class="inline-flex items-center rounded bg-muted px-1.5 py-0.5 text-xs font-medium text-muted-foreground"
    title={m.model_texts_shown_in({ language: languageName(lang) })}
  >
    <span aria-hidden="true">{lang.toUpperCase()}</span>
    <span class="sr-only">{m.model_texts_shown_in({ language: languageName(lang) })}</span>
  </span>
{/if}

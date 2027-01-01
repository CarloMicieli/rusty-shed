<script lang="ts">
  import type { Language } from '#lib/bindings.ts';
  import LanguageFallbackBadge from '#lib/components/LanguageFallbackBadge.svelte';
  import RichTextEditor from '#lib/components/RichTextEditor.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import type { ReferenceText } from '#lib/utils/localized-text.ts';
  import TextReference from '#lib/components/TextReference.svelte';

  interface Props {
    details: string;
    detailsLang: Language | null;
    currentLocale: Language;
    editable: boolean;
    /** Shown while editing */
    reference?: ReferenceText | null;
    onEditStart?: () => void;
    onSave: (value: string) => Promise<void>;
  }

  const {
    details,
    detailsLang,
    currentLocale,
    editable,
    reference = null,
    onEditStart,
    onSave
  }: Props = $props();

  const isFallback = $derived(detailsLang !== null && detailsLang !== currentLocale);
</script>

<div>
  {#if isFallback && detailsLang}
    <div class="mb-2 flex items-center gap-1 text-xs text-muted-foreground">
      <span>{m.railway_model_field_details()}</span>
      <LanguageFallbackBadge lang={detailsLang} />
    </div>
  {/if}
  <!-- A text of another language is not a draft for this one -->
  <RichTextEditor
    value={details}
    draft={isFallback ? '' : details}
    {editable}
    placeholder={m.details_placeholder()}
    onEditingChange={(isEditing) => isEditing && onEditStart?.()}
    {onSave}
  >
    {#snippet footer()}
      {#if reference}
        <div class="border-t border-border p-2"><TextReference {reference} /></div>
      {/if}
    {/snippet}
  </RichTextEditor>
</div>

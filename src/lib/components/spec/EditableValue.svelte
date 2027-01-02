<script lang="ts">
  import BadgePicker from '#lib/components/BadgePicker.svelte';
  import InPlaceEdit from '#lib/components/InPlaceEdit.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import type { Field } from '#lib/utils/fields.ts';

  interface Props {
    field: Field;
    /** What to click to fill in a missing value */
    addLabel?: string;
    /** Id of an element that explains the value */
    describedby?: string;
    class?: string;
  }

  const {
    field,
    addLabel = m.spec_add(),
    describedby,
    class: className = 'text-sm text-foreground'
  }: Props = $props();

  const edit = $derived(field.edit);

  /** What is recorded is shown even when it is not among the options */
  function displayChoice(id: string): string {
    if (edit?.kind !== 'pick') return '';
    if (id === edit.value) return field.value ?? '';
    return (
      edit.display?.(id) ?? (id && edit.options.find((option) => option.id === id)?.label) ?? id
    );
  }
</script>

{#if edit?.kind === 'text'}
  <InPlaceEdit
    value={edit.value}
    displayValue={field.value ?? undefined}
    placeholder={addLabel}
    label={field.label}
    hint={edit.hint}
    {describedby}
    inline
    skipUnchanged
    onSave={edit.onSave}
  />
{:else if edit?.kind === 'pick'}
  <span class="-mx-1.5 inline-block">
    <BadgePicker
      value={edit.value}
      options={edit.options}
      display={displayChoice}
      note={edit.note}
      noResults={edit.noResults}
      placeholder={addLabel}
      label={field.label}
      {describedby}
      onSelect={edit.onSelect}
    />
  </span>
{:else if edit?.kind === 'open'}
  <button
    type="button"
    aria-label="{field.label}: {field.value ?? addLabel}"
    aria-describedby={describedby}
    class={[
      '-mx-1 cursor-pointer rounded px-1 py-0.5 text-left transition-colors outline-none hover:bg-primary/15 focus-visible:ring-2 focus-visible:ring-ring',
      field.value === null ? 'text-sm text-muted-foreground italic' : className
    ]}
    onclick={edit.onOpen}
  >
    {field.value ?? addLabel}
  </button>
{:else if field.value !== null}
  <span class={className}>{field.value}</span>
{:else}
  <span class="text-sm text-muted-foreground italic">{m.collection_item_not_recorded()}</span>
{/if}

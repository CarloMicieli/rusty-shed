<script lang="ts">
  import BookOpen from '@lucide/svelte/icons/book-open';
  import type { PrototypeView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getPrototypeLibrary } from '../PrototypeLibrary.svelte';
  import { filterPrototypes, prototypeName } from '#lib/utils/prototypes.ts';
  import LibraryPicker from './LibraryPicker.svelte';
  import PrototypeFormDrawer from './PrototypeFormDrawer.svelte';

  const prototypeLibrary = getPrototypeLibrary();

  interface Props {
    id: string;
    selectedId: string | null;
    /** What to show for a prototype that is not in the library yet */
    pendingLabel?: string | null;
    onSelect: (prototype: PrototypeView) => void;
    error?: string;
    disabled?: boolean;
  }

  const {
    id,
    selectedId,
    pendingLabel = null,
    onSelect,
    error,
    disabled = false
  }: Props = $props();

  /** What the user typed before choosing to add a prototype; null while none is being added */
  let newClass = $state<string | null>(null);

  const selected = $derived(prototypeLibrary.findPrototype(selectedId));
  const selectedLabel = $derived(
    selected
      ? [selected.railwayCompanyName, prototypeName(selected), selected.friendlyName]
          .filter(Boolean)
          .join(' · ')
      : pendingLabel
  );
</script>

<LibraryPicker
  {id}
  label={m.rolling_stock_create_section_prototype()}
  icon={BookOpen}
  {selectedId}
  {selectedLabel}
  placeholder={m.prototypes_choose()}
  searchPlaceholder={m.prototypes_search()}
  noResults={m.rolling_stock_prototype_no_results()}
  addLabel={m.prototypes_add()}
  find={(query) => filterPrototypes(prototypeLibrary.prototypes ?? [], { query })}
  {onSelect}
  onAdd={(query) => (newClass = query)}
  required
  {error}
  {disabled}
>
  {#snippet item(prototype)}
    <span class="flex items-baseline gap-2">
      <span class="font-medium text-foreground">{prototypeName(prototype)}</span>
      <span class="truncate text-xs text-muted-foreground">{prototype.friendlyName}</span>
    </span>
    <span class="text-xs text-muted-foreground">{prototype.railwayCompanyName}</span>
  {/snippet}
</LibraryPicker>

{#if newClass !== null}
  <PrototypeFormDrawer
    seriesCode={newClass}
    onSaved={(prototype) => {
      newClass = null;
      onSelect(prototype);
    }}
    onClose={() => (newClass = null)}
  />
{/if}

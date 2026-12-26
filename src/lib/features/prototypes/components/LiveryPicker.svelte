<script lang="ts">
  import Palette from '@lucide/svelte/icons/palette';
  import type { LiveryView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getPrototypeLibrary } from '../PrototypeLibrary.svelte';
  import { filterLiveries } from '#lib/utils/prototypes.ts';
  import LibraryPicker from './LibraryPicker.svelte';
  import LiveryFormDrawer from './LiveryFormDrawer.svelte';

  const prototypeLibrary = getPrototypeLibrary();

  interface Props {
    id: string;
    /** The company of the prototype: only its liveries can be chosen */
    companyId: string | null;
    selectedId: string | null;
    /** What to show for a livery that is not in the library yet */
    pendingLabel?: string | null;
    onSelect: (livery: LiveryView | null) => void;
    disabled?: boolean;
  }

  const {
    id,
    companyId,
    selectedId,
    pendingLabel = null,
    onSelect,
    disabled = false
  }: Props = $props();

  /** What the user typed before choosing to add a livery; null while none is being added */
  let newName = $state<string | null>(null);

  const selected = $derived(prototypeLibrary.findLivery(selectedId));
</script>

<LibraryPicker
  {id}
  label={m.rolling_stock_field_livery()}
  icon={Palette}
  {selectedId}
  selectedLabel={selected?.name ?? pendingLabel}
  placeholder={companyId ? m.liveries_choose() : m.liveries_choose_prototype_first()}
  searchPlaceholder={m.liveries_search()}
  noResults={m.liveries_no_results()}
  addLabel={m.liveries_add()}
  clearLabel={m.liveries_clear()}
  find={(query) => filterLiveries(prototypeLibrary.liveries ?? [], { query, companyId })}
  onSelect={(livery: LiveryView) => onSelect(livery)}
  onAdd={(query) => (newName = query)}
  onClear={() => onSelect(null)}
  disabled={disabled || !companyId}
>
  {#snippet item(livery)}
    {livery.name}
  {/snippet}
</LibraryPicker>

{#if newName !== null && companyId}
  <LiveryFormDrawer
    {companyId}
    isCompanyFixed
    name={newName}
    onSaved={(livery) => {
      newName = null;
      onSelect(livery);
    }}
    onClose={() => (newName = null)}
  />
{/if}

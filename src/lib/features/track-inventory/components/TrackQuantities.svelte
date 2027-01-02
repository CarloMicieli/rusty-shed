<script lang="ts" module>
  import type { TrackInventoryItemView } from '#lib/bindings.ts';
  import type { SafeResult } from '#lib/shared/domain/index.ts';

  export type SaveQuantities = (
    item: TrackInventoryItemView,
    quantity: number,
    required: number
  ) => Promise<SafeResult<unknown>>;
</script>

<script lang="ts">
  import InPlaceEdit from '#lib/components/InPlaceEdit.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { orReject } from '#lib/utils/fields.ts';
  import { parseCount } from '../utils/track-items';

  interface Props {
    /** Missing for a track that is only known from its purchases, whose quantities are fixed */
    item?: TrackInventoryItemView;
    onSave: SaveQuantities;
  }

  const { item, onSave }: Props = $props();

  const counts = $derived([
    {
      id: 'have',
      label: m.track_have(),
      value: item?.quantity ?? 0,
      // With none left the piece would leave the inventory, which has its own action
      save: async (track: TrackInventoryItemView, text: string) =>
        orReject(onSave(track, parseCount(text, 1), track.required))
    },
    {
      id: 'need',
      label: m.track_need(),
      value: item?.required ?? 0,
      save: async (track: TrackInventoryItemView, text: string) =>
        orReject(onSave(track, track.quantity, parseCount(text, 0)))
    }
  ]);
</script>

<dl class="grid grid-cols-2 gap-4">
  {#each counts as { id, label, value, save } (id)}
    <div>
      <dt class="text-sm text-muted-foreground">{label}</dt>
      <dd class="mt-1">
        {#if item}
          <InPlaceEdit
            value={String(value)}
            {label}
            inline
            inputmode="numeric"
            class="mx-0! min-w-11 rounded-md border border-border px-2.5 max-md:min-h-11"
            skipUnchanged
            onSave={(text) => save(item, text)}
          />
        {:else}
          {value}
        {/if}
      </dd>
    </div>
  {/each}
</dl>

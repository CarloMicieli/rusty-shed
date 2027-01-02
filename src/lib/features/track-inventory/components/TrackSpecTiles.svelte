<script lang="ts">
  import Layers from '@lucide/svelte/icons/layers';
  import MoveHorizontal from '@lucide/svelte/icons/move-horizontal';
  import Ruler from '@lucide/svelte/icons/ruler';
  import TrainTrack from '@lucide/svelte/icons/train-track';
  import Zap from '@lucide/svelte/icons/zap';
  import type { ComponentProps } from 'svelte';
  import type { TrackProductView } from '#lib/bindings.ts';
  import SpecTile from '#lib/components/spec/SpecTile.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { powerMethodLabel } from '#lib/utils/enum-options.ts';
  import { trackCodeLabel, trackLength, trackTypeLabel } from '../utils/track-items';

  interface Props {
    product: TrackProductView;
  }

  const { product }: Props = $props();

  const tiles = $derived.by((): ComponentProps<typeof SpecTile>[] => {
    const power = product.power_method;
    return [
      {
        field: {
          id: 'scale',
          label: m.track_product_field_scale(),
          value: product.scale ?? null
        },
        icon: Ruler,
        explanation: m.track_spec_scale()
      },
      {
        field: {
          id: 'power',
          label: m.track_product_field_power_method(),
          value: power ? powerMethodLabel(power) : null
        },
        icon: power === 'TRIX_EXPRESS' ? Zap : undefined,
        symbol: power === 'DC' ? '=' : power === 'AC' ? '~' : undefined,
        explanation: m.track_spec_power()
      },
      {
        field: {
          id: 'type',
          label: m.track_product_type(),
          value: trackTypeLabel(product.track_type)
        },
        icon: TrainTrack,
        explanation: m.track_spec_type()
      },
      {
        field: {
          id: 'code',
          label: m.track_product_track_code(),
          value: trackCodeLabel(product.track_code)
        },
        explanation: m.track_spec_code()
      },
      {
        field: {
          id: 'length',
          label: m.track_product_length(),
          value: trackLength(product.length)
        },
        icon: MoveHorizontal,
        explanation: m.track_spec_length()
      },
      {
        field: {
          id: 'radius',
          label: m.track_product_radius(),
          value: trackLength(product.radius)
        },
        symbol: 'R',
        explanation: m.track_spec_radius()
      },
      {
        field: {
          id: 'roadbed',
          label: m.track_roadbed(),
          value: product.with_roadbed ? m.track_roadbed_with() : m.track_roadbed_without()
        },
        icon: Layers,
        explanation: m.track_spec_roadbed()
      }
    ].filter(({ field }) => field.value !== null);
  });
</script>

<div data-testid="specs" class="flex flex-wrap items-start gap-2">
  {#each tiles as tile (tile.field.id)}
    <SpecTile {...tile} class="max-md:min-h-11 max-md:min-w-11" />
  {/each}
</div>

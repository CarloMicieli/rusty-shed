<script lang="ts">
  import Heart from '@lucide/svelte/icons/heart';
  import * as m from '#lib/paraglide/messages.js';
  import type { SelectOption } from '#lib/types/select-option.ts';

  interface Props {
    option: SelectOption;
  }

  const { option }: Props = $props();
</script>

{#if option.isFavourite}
  <span class="flex min-w-0 items-center gap-1.5">
    <Heart size={12} class="shrink-0 fill-current text-primary" aria-hidden="true" />
    <span class="truncate">{option.label}</span>
    <span class="sr-only">({m.seller_option_favourite()})</span>
  </span>
{:else}
  {option.label}
{/if}

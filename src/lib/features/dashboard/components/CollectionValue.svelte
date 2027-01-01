<script lang="ts">
  import Eye from '@lucide/svelte/icons/eye';
  import EyeOff from '@lucide/svelte/icons/eye-off';
  import type { MonetaryAmount } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';

  interface Props {
    value: MonetaryAmount | null;
  }

  const { value }: Props = $props();

  const STORAGE_KEY = 'home:hide-collection-value';

  function readHidden(): boolean {
    try {
      return localStorage.getItem(STORAGE_KEY) === 'true';
    } catch {
      return false;
    }
  }

  let hidden = $state(readHidden());

  function toggle() {
    hidden = !hidden;
    try {
      localStorage.setItem(STORAGE_KEY, String(hidden));
    } catch (error) {
      console.warn('[home] Failed to remember the hidden value', error);
    }
  }
</script>

<section
  aria-labelledby="home-value"
  class="flex items-center gap-3 rounded-lg border border-border bg-card p-4"
>
  {#if value}
    {const label = $derived(hidden ? m.home_value_show() : m.home_value_hide())}
    <Button
      variant="ghost"
      size="icon"
      class="-mx-2 shrink-0"
      aria-label={label}
      title={label}
      onclick={toggle}
    >
      {#if hidden}
        <EyeOff aria-hidden="true" />
      {:else}
        <Eye aria-hidden="true" />
      {/if}
    </Button>
  {/if}
  <div class="min-w-0">
    <h3 id="home-value" class="text-sm font-medium text-muted-foreground">
      {m.home_collection_value()}
    </h3>
    <p class="text-3xl font-semibold wrap-anywhere text-foreground tabular-nums">
      {#if !value}
        —
      {:else if hidden}
        <span aria-hidden="true">••••••</span>
        <span class="sr-only">{m.home_value_hidden()}</span>
      {:else}
        {regionalManager.formatCurrencyWith(value.amount, value.currency)}
      {/if}
    </p>
  </div>
</section>

<script lang="ts">
  import Eye from '@lucide/svelte/icons/eye';
  import EyeOff from '@lucide/svelte/icons/eye-off';
  import type { MonetaryAmount } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';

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

<section aria-labelledby="home-value">
  <h2 id="home-value" class="text-sm font-medium text-muted-foreground">
    {m.home_collection_value()}
  </h2>
  <div class="flex min-h-11 items-center gap-2">
    {#if value}
      {const label = $derived(hidden ? m.home_value_show() : m.home_value_hide())}
      <Button
        variant="ghost"
        size="icon"
        class="-ml-2"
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
    <p class="text-3xl font-semibold text-foreground tabular-nums">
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

<script lang="ts">
  import { onMount } from 'svelte';
  import { Button, Skeleton } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { AboutState } from '../AboutState.svelte';

  const about = new AboutState();
  const info = $derived(about.info);

  const details = $derived(
    info && [
      { label: m.settings_about_version(), value: info.version },
      {
        label: info.authors.length > 1 ? m.settings_about_authors() : m.settings_about_author(),
        value: info.authors.join(', ')
      },
      { label: m.settings_about_license(), value: info.license }
    ]
  );

  onMount(() => void about.load());
</script>

<section
  aria-labelledby="about-title"
  class="rounded-lg border border-border bg-card p-4 select-text md:p-6"
>
  <h2 id="about-title" class="text-xl font-semibold">{m.app_name()}</h2>

  {#if info && details}
    <!-- It comes from Cargo.toml, in English only -->
    <p lang="en" class="mt-1 max-w-prose text-sm text-muted-foreground">{info.description}</p>
    <dl class="mt-4 divide-y divide-border">
      {#each details as { label, value } (label)}
        <div class="flex flex-col gap-1 py-3 last:pb-0 sm:flex-row sm:gap-6">
          <dt class="text-sm text-muted-foreground sm:w-40">{label}</dt>
          <dd class="text-sm font-medium wrap-anywhere text-foreground">{value}</dd>
        </div>
      {/each}
    </dl>
  {:else if about.hasFailed}
    <div class="mt-3 space-y-3" role="alert">
      <p class="text-sm text-muted-foreground">{m.settings_about_error()}</p>
      <Button variant="outline" onclick={() => void about.load()}>{m.errors_retry_page()}</Button>
    </div>
  {:else}
    <div class="mt-3" role="status" aria-label={m.settings_about_loading()}>
      <Skeleton class="h-32 w-full" />
    </div>
  {/if}
</section>

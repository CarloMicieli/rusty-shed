<script lang="ts">
  import type { Snippet } from 'svelte';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { PageHeader } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    title: string;
    description: string;
    actions?: Snippet;
  }

  const { title, description, actions }: Props = $props();

  const tabs = [
    {
      href: resolve('accessories/tracks'),
      label: m.app_railway_tracks()
    },
    { href: resolve('accessories/scenery'), label: m.app_scenery() }
  ];
</script>

<div
  class="-mx-4 -mt-4 border-b border-border bg-card/50 px-4 pt-3 md:px-6 md:pt-4 lg:-mx-8 lg:-mt-8"
>
  <PageHeader compact {title} subtitle={m.app_accessories()} {description} {actions} />

  <nav aria-label={m.app_accessories()} class="mt-2 flex gap-2">
    {#each tabs as { href, label } (href)}
      {const active = $derived(page.url.pathname === href)}
      <!-- eslint-disable svelte/no-navigation-without-resolve -- resolved above -->
      <a
        {href}
        aria-current={active ? 'page' : undefined}
        class={[
          '-mb-px flex h-11 items-center border-b-2 px-3 text-sm transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset md:h-10',
          active
            ? 'border-primary font-medium text-foreground'
            : 'border-transparent text-muted-foreground hover:text-foreground'
        ]}
      >
        {label}
      </a>
      <!-- eslint-enable svelte/no-navigation-without-resolve -->
    {/each}
  </nav>
</div>

<script lang="ts">
  /**
   * The logo and the name of the app, for the sidebar and for the PageBar of the home page.
   * The name has the two colours of the logo: one for its first word, one for the rest.
   */
  import * as m from '#lib/paraglide/messages.js';
  import AppLogo from './AppLogo.svelte';

  interface Props {
    class?: string;
  }

  const { class: className = '' }: Props = $props();

  const words = $derived(m.app_name().split(' '));
</script>

<div class={['flex min-w-0 items-center gap-3 text-sidebar-primary', className]}>
  <AppLogo size={36} class="shrink-0" />
  <!-- The capitals of the font sit high in their line. The theme colours each h1, but not its spans. -->
  <h1 class="truncate pt-1 font-bebas text-3xl leading-none tracking-wide">
    <span class="text-sidebar-primary">{words[0]}</span>
    <span class="text-sidebar-foreground">{words.slice(1).join(' ')}</span>
  </h1>
</div>

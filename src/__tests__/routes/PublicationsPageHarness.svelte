<script lang="ts">
  import { untrack } from 'svelte';
  import {
    setPublicationsContext,
    type PublicationsState
  } from '#lib/features/publications/index.ts';
  import PublicationsPage from '../../routes/publications/+page.svelte';

  const { publications }: { publications: PublicationsState } = $props();

  setPublicationsContext(untrack(() => publications));
</script>

<PublicationsPage />

<script lang="ts">
  import LibrarySection from '#lib/features/settings/components/library/LibrarySection.svelte';
  import { LibraryState, setLibraryContext } from '#lib/features/settings/LibraryState.svelte.ts';
  import type { LibraryTab } from '#lib/features/settings/library-types.ts';

  interface Props {
    tab?: LibraryTab;
    library?: LibraryState;
  }

  let { tab = 'manufacturers', library = new LibraryState() }: Props = $props();

  // svelte-ignore state_referenced_locally
  library.tab = tab;
  // svelte-ignore state_referenced_locally
  setLibraryContext(library);
</script>

<LibrarySection />

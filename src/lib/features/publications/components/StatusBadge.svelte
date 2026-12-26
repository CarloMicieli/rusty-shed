<script lang="ts">
  import type { PublicationStatus } from '#lib/bindings.ts';
  import { Badge } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    status: PublicationStatus;
  }

  const { status }: Props = $props();
</script>

{#if status === 'OWNED'}
  <Badge variant="secondary">{m.publications_status_owned()}</Badge>
{:else}
  <Badge variant="outline" class="border-primary">{m.publications_status_wanted()}</Badge>
{/if}

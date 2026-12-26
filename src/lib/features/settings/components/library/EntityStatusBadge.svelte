<script lang="ts">
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import type { EntityStatusBadge } from '#lib/features/settings/types.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    badge: EntityStatusBadge;
  }

  const { badge }: Props = $props();
</script>

<Badge variant={badge.kind === 'unused' ? 'outline' : 'secondary'}>
  {#if badge.kind === 'protected'}
    {m.settings_library_status_protected()}
  {:else if badge.kind === 'in-use'}
    {m.settings_library_status_in_use({ count: badge.usageCount })}
  {:else}
    {m.settings_library_status_unused()}
  {/if}
</Badge>

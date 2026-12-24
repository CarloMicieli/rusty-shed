<script lang="ts">
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';

  interface Props {
    title: string;
    subtitle?: string;
    /** With an error something is not imported, with a warning everything is */
    kind: 'error' | 'warning';
    issues: { message: string; detail?: string | null }[];
  }

  const { title, subtitle, kind, issues }: Props = $props();
  const Icon = $derived(kind === 'error' ? CircleAlert : TriangleAlert);
</script>

{#if issues.length > 0}
  <section
    class={[
      'rounded-lg border p-4',
      kind === 'error'
        ? 'border-destructive/50 bg-destructive/10'
        : 'border-amber-600/40 bg-amber-600/10'
    ]}
  >
    <h3 class="flex items-center gap-2 text-sm font-semibold">
      <Icon size={16} aria-hidden="true" class="shrink-0" />
      {title}
      <span class="font-normal text-muted-foreground tabular-nums">{issues.length}</span>
    </h3>
    {#if subtitle}<p class="mt-1 text-sm text-muted-foreground">{subtitle}</p>{/if}
    <ul class="mt-3 max-h-60 space-y-2 overflow-y-auto text-sm">
      <!-- The same message can come back for several records -->
      {#each issues as issue, index (index)}
        <li class="break-words">
          {issue.message}
          {#if issue.detail}
            <span class="block text-xs text-muted-foreground">{issue.detail}</span>
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}

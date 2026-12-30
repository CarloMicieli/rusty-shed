<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import HeaderAction from '#lib/components/HeaderAction.svelte';
  import PageBar from '#lib/components/PageBar.svelte';
  import PageHeader from '#lib/components/PageHeader.svelte';

  interface Props {
    title: string;
    subtitle: string;
    description: string;
    hasHeader: boolean;
    action: ComponentProps<typeof HeaderAction>;
  }

  const { title, subtitle, description, hasHeader, action }: Props = $props();
</script>

<header><PageBar /></header>
<main>
  {#if hasHeader}
    <PageHeader {title} {subtitle} {description}>
      {#snippet actions()}
        <HeaderAction {...action} />
      {/snippet}
    </PageHeader>
  {/if}
</main>

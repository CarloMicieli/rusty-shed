<script lang="ts">
  import { onMount } from 'svelte';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import DetailBackLink from '#lib/components/DetailBackLink.svelte';
  import { Button, EmptyState, Skeleton } from '#lib/components/index.ts';
  import MissingModelList from '#lib/features/train-formations/components/MissingModelList.svelte';
  import { TrainFormationState } from '#lib/features/train-formations/TrainFormationState.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';

  const formations = new TrainFormationState();

  onMount(() => {
    void formations.loadMissing();
  });
</script>

<svelte:head>
  <title>{m.formations_missing_models()} — {m.formations_page_title()}</title>
</svelte:head>

<div class="mb-10 w-full">
  <DetailBackLink path="/train-formations" ariaLabel={m.formations_back()} class="mb-4" />
  <h1 class="text-2xl font-bold text-foreground lg:text-3xl">{m.formations_missing_models()}</h1>
  <p class="mb-6 max-w-prose text-muted-foreground">{m.formations_missing_hint()}</p>

  {#if formations.missingError}
    <div
      class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
      role="alert"
    >
      <p class="text-sm text-muted-foreground">{getErrorMessage(formations.missingError)}</p>
      <Button
        variant="outline"
        disabled={formations.isMissingLoading}
        onclick={() => void formations.loadMissing()}
      >
        {m.maintenance_error_retry()}
      </Button>
    </div>
  {:else if formations.missing === null}
    <div class="space-y-3" role="status" aria-label={m.app_loading()}>
      {#each { length: 6 }, i (i)}
        <Skeleton class="h-16 w-full" />
      {/each}
    </div>
  {:else if formations.missing.length === 0}
    <EmptyState
      icon={TrainFront}
      title={m.formations_missing_none()}
      description={m.formations_missing_none_hint()}
    />
  {:else}
    <MissingModelList missing={formations.missing} />
  {/if}
</div>

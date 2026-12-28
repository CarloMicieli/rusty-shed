<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import Combine from '@lucide/svelte/icons/combine';
  import Plus from '@lucide/svelte/icons/plus';
  import Tags from '@lucide/svelte/icons/tags';
  import type {
    CreateTrainFormationArgs,
    TrainFormationDetail,
    TrainFormationSummary
  } from '#lib/bindings.ts';
  import { Button, EmptyState, Input, PageHeader, Skeleton } from '#lib/components/index.ts';
  import CategoriesDrawer from '#lib/features/train-formations/components/CategoriesDrawer.svelte';
  import ConfirmDeleteDialog from '#lib/features/train-formations/components/ConfirmDeleteDialog.svelte';
  import DuplicateFormationDialog from '#lib/features/train-formations/components/DuplicateFormationDialog.svelte';
  import FormationDrawer from '#lib/features/train-formations/components/FormationDrawer.svelte';
  import FormationTable from '#lib/features/train-formations/components/FormationTable.svelte';
  import { TrainFormationState } from '#lib/features/train-formations/TrainFormationState.svelte.ts';
  import { formationMatches } from '#lib/features/train-formations/utils/formation-vehicles.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';

  const formations = new TrainFormationState();

  let query = $state('');
  /** The open drawer; without a formation, it creates one */
  let drawer = $state.raw<{ formation: TrainFormationDetail | null } | null>(null);
  let isManagingCategories = $state(false);
  let toDuplicate = $state.raw<TrainFormationSummary | null>(null);
  let toDelete = $state.raw<TrainFormationSummary | null>(null);

  const matching = $derived(
    formations.summaries.filter((formation) => formationMatches(formation, query))
  );

  /** The places without a model, over all the trains */
  const missingCount = $derived(
    formations.summaries.reduce((sum, { planned_count }) => sum + planned_count, 0)
  );

  onMount(() => {
    void formations.load();
    void formations.loadCategories();
  });

  /** The formation whose drawer is about to open */
  let openingId: string | null = null;

  async function openEditor({ id }: TrainFormationSummary) {
    openingId = id;
    // The list doesn't have everything that can be edited
    await formations.loadDetail(id);
    // Another one was chosen in the meantime
    if (openingId !== id) return;
    const { detail, detailError } = formations;
    // An older answer could undo what was changed since
    if (detailError) toaster.error(getErrorMessage(detailError));
    else if (detail) drawer = { formation: detail };
  }

  async function handleSave(args: CreateTrainFormationArgs): Promise<SafeResult<unknown>> {
    const edited = drawer?.formation;
    if (edited) return formations.update(edited.id, args);
    const result = await formations.create(args);
    if (!result.ok) return result;
    // The drawer would ask about its changes, which are saved by now
    drawer = null;
    await tick();
    // A new train is empty, so the next step is to add its vehicles
    await goto(resolve(`train-formations/${encodeURIComponent(result.data)}`));
    return result;
  }

  function askToDuplicate(formation: TrainFormationSummary) {
    // Without models there is nothing to choose
    if (formation.owned_count > 0) toDuplicate = formation;
    else void duplicate(formation, false);
  }

  async function duplicate({ id }: TrainFormationSummary, withModels: boolean) {
    toDuplicate = null;
    const result = await formations.duplicate(id, withModels);
    if (!result.ok) {
      toaster.error(getErrorMessage(result.error));
      return;
    }
    toaster.success(m.formations_duplicated({ name: result.data.name }));
    await goto(resolve(`train-formations/${encodeURIComponent(result.data.id)}`));
  }

  async function handleDelete() {
    const formation = toDelete;
    toDelete = null;
    if (!formation) return;
    const result = await formations.delete(formation.id);
    if (!result.ok) toaster.error(getErrorMessage(result.error));
  }
</script>

<svelte:head>
  <title>{m.formations_page_title()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div
    class="-mx-4 -mt-4 border-b border-border bg-card/50 px-4 py-3 md:px-6 md:py-4 lg:-mx-8 lg:-mt-8"
  >
    <PageHeader
      compact
      title={m.formations_page_title()}
      subtitle={m.app_nav_group_layout()}
      description={m.formations_description()}
    >
      {#snippet actions()}
        <Button
          variant="outline"
          class="h-11 md:h-9"
          aria-label={m.formations_categories()}
          onclick={() => (isManagingCategories = true)}
        >
          <Tags size={18} aria-hidden="true" />
          <span class="hidden md:inline">{m.formations_categories()}</span>
        </Button>
        {#if formations.summaries.length > 0}
          <Button
            variant="rusty"
            class="h-11 md:h-9"
            aria-label={m.formations_new_formation()}
            onclick={() => (drawer = { formation: null })}
          >
            <Plus size={18} aria-hidden="true" />
            <span class="md:hidden">{m.formations_new_short()}</span>
            <span class="hidden md:inline">{m.formations_new_formation()}</span>
          </Button>
        {/if}
      {/snippet}
    </PageHeader>
  </div>

  <div class="space-y-4 pt-4 md:pt-6">
    {#if formations.error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.formations_error_load()}</p>
        <p class="text-sm text-muted-foreground">{getErrorMessage(formations.error)}</p>
        <Button
          variant="outline"
          disabled={formations.isLoading}
          onclick={() => void formations.load()}
        >
          {m.maintenance_error_retry()}
        </Button>
      </div>
    {:else if !formations.hasLoaded}
      <div class="space-y-3" role="status" aria-label={m.app_loading()}>
        {#each { length: 6 }, i (i)}
          <Skeleton class="h-16 w-full" />
        {/each}
      </div>
    {:else if formations.summaries.length === 0}
      <EmptyState
        icon={Combine}
        ctaIcon={Plus}
        title={m.formations_empty_heading()}
        description={m.formations_empty_sub()}
        ctaLabel={m.formations_new_formation()}
        onCta={() => (drawer = { formation: null })}
      />
    {:else}
      <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
        <Input
          type="search"
          class="h-11 w-full md:h-9 md:max-w-xl md:flex-1"
          aria-label={m.formations_search()}
          placeholder={m.formations_search()}
          bind:value={query}
        />
        {#if missingCount > 0}
          <a
            href={resolve('/train-formations/missing')}
            class="rounded-sm text-sm underline underline-offset-2 outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            {m.formations_missing_models_count({ count: missingCount })}
          </a>
        {/if}
      </div>
      {#if matching.length > 0}
        <FormationTable
          formations={matching}
          onEdit={(formation) => void openEditor(formation)}
          onDuplicate={askToDuplicate}
          onDelete={(formation) => (toDelete = formation)}
        />
      {:else}
        <div
          class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
        >
          <p class="text-lg font-semibold">{m.depot_no_results()}</p>
          <Button variant="outline" onclick={() => (query = '')}>
            {m.collection_clear_filters()}
          </Button>
        </div>
      {/if}
    {/if}
  </div>
</div>

{#if drawer}
  <FormationDrawer
    categories={formations.categories}
    formation={drawer.formation}
    onSave={handleSave}
    onClose={() => (drawer = null)}
  />
{/if}

{#if isManagingCategories}
  <CategoriesDrawer
    categories={formations.categories}
    onCreate={(name) => formations.createCategory(name)}
    onRename={(id, name) => formations.renameCategory(id, name)}
    onDelete={(id) => formations.deleteCategory(id)}
    onClose={() => (isManagingCategories = false)}
  />
{/if}

{#if toDuplicate}
  {const formation = $derived(toDuplicate)}
  <DuplicateFormationDialog
    name={formation.name}
    onChoose={(withModels) => void duplicate(formation, withModels)}
    onClose={() => (toDuplicate = null)}
  />
{/if}

{#if toDelete}
  <ConfirmDeleteDialog
    title={m.formations_delete_formation()}
    description={m.formations_delete_description({ name: toDelete.name })}
    onConfirm={() => void handleDelete()}
    onClose={() => (toDelete = null)}
  />
{/if}

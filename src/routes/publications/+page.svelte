<script lang="ts">
  import { onMount } from 'svelte';
  import LibraryBig from '@lucide/svelte/icons/library-big';
  import Plus from '@lucide/svelte/icons/plus';
  import type {
    MagazineSeriesView,
    MissingIssues,
    Ownership,
    Publication,
    PublicationStatus,
    PublicationView
  } from '#lib/bindings.ts';
  import { Button, EmptyState, HeaderAction, PageHeader, Skeleton } from '#lib/components/index.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { RenameInventoryDialog } from '#lib/features/accessories/index.ts';
  import { getPublicationsContext } from '#lib/features/publications/index.ts';
  import OwnershipDialog from '#lib/features/publications/components/OwnershipDialog.svelte';
  import PublicationDetailsDrawer from '#lib/features/publications/components/PublicationDetailsDrawer.svelte';
  import PublicationFilters from '#lib/features/publications/components/PublicationFilters.svelte';
  import PublicationFormDrawer from '#lib/features/publications/components/PublicationFormDrawer.svelte';
  import PublicationsTable from '#lib/features/publications/components/PublicationsTable.svelte';
  import PurchaseDialog from '#lib/features/publications/components/PurchaseDialog.svelte';
  import SeriesHeader from '#lib/features/publications/components/SeriesHeader.svelte';
  import { publicationTitle } from '#lib/features/publications/utils/publications.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    publicationForm,
    type PublicationForm
  } from '#lib/features/publications/schemas/publication-forms.ts';
  import {
    getErrorMessage,
    type NormalizedError,
    type SafeResult
  } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';

  interface Confirmation {
    title: string;
    message: string;
    action: string;
    failure: (error: NormalizedError) => string;
    run: () => Promise<SafeResult<unknown>>;
  }

  const publications = getPublicationsContext();

  let shownId = $state<string | null>(null);
  let formOpen = $state(false);
  let edited = $state.raw<Publication | null>(null);
  let initial = $state.raw<Partial<PublicationForm>>({});
  let statusChange = $state.raw<{ item: PublicationView; status: PublicationStatus } | null>(null);
  let purchased = $state.raw<PublicationView | null>(null);
  let renameOpen = $state(false);
  let renamed = $state.raw<MagazineSeriesView | null>(null);
  let confirmation = $state.raw<Confirmation | null>(null);

  const shown = $derived(
    publications.publications?.find(({ publication }) => publication.id === shownId) ?? null
  );

  function add(values: Partial<PublicationForm> = {}) {
    edited = null;
    // Whoever looks at the magazines only is likely to add one
    const types = publications.filters.groups.find(({ id }) => id === 'type')?.options ?? [];
    const [type, ...others] = types.filter(({ selected }) => selected);
    const isMagazine = type?.value === 'MAGAZINE' && others.length === 0;
    initial = { type: isMagazine ? 'MAGAZINE' : 'BOOK', ...values };
    formOpen = true;
  }

  /** Starts from the issue before the gap, as the language and kind of period rarely change */
  function addMissing(series: MagazineSeriesView, { from, year }: MissingIssues) {
    const issues = (publications.publications ?? []).filter(
      ({ publication: { details } }) =>
        details.type === 'MAGAZINE' && details.series.id === series.id
    );
    const previous = issues.find(
      ({ publication: { details } }) =>
        details.type === 'MAGAZINE' &&
        Number(details.number) === from - 1 &&
        (year == null || details.period.year === year)
    );
    const { language, periodKind } = publicationForm((previous ?? issues[0])?.publication ?? null);
    add({
      type: 'MAGAZINE',
      ...(language && { language }),
      periodKind,
      seriesName: series.name,
      number: String(from),
      year: year ?? null,
      status: 'WANTED'
    });
  }

  function edit({ publication }: PublicationView) {
    edited = publication;
    formOpen = true;
  }

  function rename(series: MagazineSeriesView) {
    renamed = series;
    renameOpen = true;
  }

  async function setOwnership(id: string, ownership: Ownership | null) {
    const result = await publications.setOwnership(id, ownership);
    if (!result.ok) toaster.error({ title: m.publications_error_status() });
  }

  function removeOwnership({ publication, ownership, purchase }: PublicationView) {
    if (!ownership || (!ownership.acquiredAt && !ownership.notes && !purchase)) {
      void setOwnership(publication.id, null);
      return;
    }
    const action =
      ownership.status === 'OWNED' ? m.publications_remove_owned() : m.publications_remove_wanted();
    confirmation = {
      title: action,
      message: purchase
        ? m.publications_remove_purchase_confirm_message({ title: publicationTitle(publication) })
        : m.publications_remove_confirm_message({ title: publicationTitle(publication) }),
      action,
      failure: () => m.publications_error_status(),
      run: () => publications.setOwnership(publication.id, null)
    };
  }

  function removePurchase({ publication }: PublicationView) {
    confirmation = {
      title: m.publications_purchase_remove(),
      message: m.publications_purchase_remove_confirm({ title: publicationTitle(publication) }),
      action: m.publications_purchase_remove(),
      failure: () => m.publications_error_remove_purchase(),
      run: () => publications.setPurchase(publication.id, null)
    };
  }

  function confirmDelete({ publication }: PublicationView) {
    confirmation = {
      title: m.publications_delete_confirm_title(),
      message: m.publications_delete_confirm_message({ title: publicationTitle(publication) }),
      action: m.common_delete(),
      failure: ({ reason }) =>
        reason?.code === 'IN_USE'
          ? m.publications_error_delete_purchased()
          : m.publications_error_delete(),
      run: () => publications.delete(publication.id)
    };
  }

  async function handleConfirm() {
    const confirmed = confirmation;
    confirmation = null;
    if (!confirmed) return;
    const result = await confirmed.run();
    if (!result.ok) toaster.error({ title: confirmed.failure(result.error) });
  }

  onMount(() => {
    void publications.load();
  });
</script>

<svelte:head>
  <title>{m.app_publications()}</title>
</svelte:head>

{#snippet table(items: PublicationView[], label: string)}
  <PublicationsTable
    {items}
    {label}
    sort={publications.sort}
    onSort={(column) => publications.toggleSort(column)}
    onShow={({ publication }) => (shownId = publication.id)}
    onEdit={edit}
    onDelete={confirmDelete}
  />
{/snippet}

<div class="mb-10 space-y-6">
  <PageHeader
    title={m.app_publications()}
    subtitle={m.app_nav_group_library()}
    description={m.publications_subtitle()}
  >
    {#snippet actions()}
      <HeaderAction label={m.publications_add()} icon={Plus} onclick={() => add()} />
    {/snippet}
  </PageHeader>

  {#if publications.error}
    <div
      class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
      role="alert"
    >
      <p class="font-semibold text-destructive">{m.publications_error_load()}</p>
      <p class="text-sm text-muted-foreground">{getErrorMessage(publications.error)}</p>
      <Button
        variant="outline"
        disabled={publications.isLoading}
        onclick={() => void publications.load()}
      >
        {m.maintenance_error_retry()}
      </Button>
    </div>
  {:else if publications.publications === null}
    <div class="space-y-3" role="status" aria-label={m.publications_loading()}>
      {#each { length: 6 }, i (i)}
        <Skeleton class="h-20 w-full" />
      {/each}
    </div>
  {:else if publications.publications.length === 0}
    <EmptyState
      icon={LibraryBig}
      title={m.publications_empty_title()}
      description={m.publications_empty_message()}
      ctaLabel={m.publications_add()}
      onCta={() => add()}
    />
  {:else}
    <PublicationFilters />
    {#if publications.visible.length === 0}
      <div
        class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
      >
        <p class="text-lg font-semibold">{m.depot_no_results()}</p>
        <Button variant="outline" onclick={() => publications.clearFilters()}>
          {m.collection_clear_filters()}
        </Button>
      </div>
    {:else if publications.bySeries}
      {#each publications.groups as { series, items } (series?.id ?? 'books')}
        <section class="space-y-3">
          {#if series}
            <SeriesHeader
              {series}
              count={items.length}
              onRename={() => rename(series)}
              onAddMissing={(missing) => addMissing(series, missing)}
            />
          {:else}
            <h2 class="text-lg font-semibold">
              {m.publications_type_books()}
              <span class="ml-1 text-sm font-normal text-muted-foreground tabular-nums">
                {items.length}
              </span>
            </h2>
          {/if}
          {@render table(items, series?.name ?? m.publications_type_books())}
        </section>
      {/each}
    {:else}
      {@render table(publications.visible, m.app_publications())}
    {/if}
  {/if}
</div>

<PublicationDetailsDrawer
  item={shown}
  onClose={() => (shownId = null)}
  onEdit={() => shown && edit(shown)}
  onDelete={() => shown && confirmDelete(shown)}
  onMarkOwned={() => shown && (statusChange = { item: shown, status: 'OWNED' })}
  onAddToWantList={() =>
    shown &&
    void setOwnership(shown.publication.id, { status: 'WANTED', acquiredAt: null, notes: null })}
  onEditOwnership={() =>
    shown?.ownership && (statusChange = { item: shown, status: shown.ownership.status })}
  onRemoveOwnership={() => shown && removeOwnership(shown)}
  onEditPurchase={() => (purchased = shown)}
  onRemovePurchase={() => shown && removePurchase(shown)}
/>
<PublicationFormDrawer bind:open={formOpen} publication={edited} {initial} />
<RenameInventoryDialog
  bind:open={renameOpen}
  title={m.publications_series_rename()}
  currentName={renamed?.name}
  onRename={async (newName) => {
    if (renamed) return publications.renameSeries(renamed.id, newName);
  }}
  failureMessage={({ kind }) =>
    kind === 'conflict' ? m.publications_error_rename_duplicate() : m.publications_error_rename()}
/>

{#if statusChange}
  {const { item, status } = $derived(statusChange)}
  <OwnershipDialog
    {item}
    {status}
    onSave={(ownership) => publications.setOwnership(item.publication.id, ownership)}
    onClose={() => (statusChange = null)}
  />
{/if}

{#if purchased}
  {const { id } = $derived(purchased.publication)}
  <PurchaseDialog
    item={purchased}
    onSave={(purchase) => publications.setPurchase(id, purchase)}
    onClose={() => (purchased = null)}
  />
{/if}

{#if confirmation}
  <AlertDialog.Root open onOpenChange={(open) => !open && (confirmation = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{confirmation.title}</AlertDialog.Title>
        <AlertDialog.Description>{confirmation.message}</AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void handleConfirm()}>
          {confirmation.action}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}

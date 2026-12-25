<script lang="ts">
  import { onMount } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import { Button } from '$lib/components/ui/button';
  import { Skeleton } from '$lib/components/ui/skeleton';
  import * as m from '$lib/paraglide/messages.js';
  import { QuickAddShell } from '$lib/components/drawer';
  import QuickAddEntityForm from '$lib/features/quick-add/QuickAddEntityForm.svelte';
  import type { QuickAddTarget } from '$lib/features/quick-add/types';
  import { settingsState } from '$lib/features/settings/SettingsState.svelte';
  import { commands, type CommandError, type Manufacturer, type Seller } from '$lib/bindings';
  import { toaster } from '$lib/toaster';
  import {
    getBuyers,
    getManufacturers,
    getSellers,
    type LibraryEntityRow
  } from '$lib/services/entityLibrary';
  import { mapFormToUpdatePayload, mapSellerToForm } from '$lib/services/sellerAdapter';
  import DeleteEntityDialog from './DeleteEntityDialog.svelte';
  import MergeEntityDialog from './MergeEntityDialog.svelte';
  import EntitySearch from './EntitySearch.svelte';
  import EntityTabs from './EntityTabs.svelte';

  let quickFormIntent = $state<'create' | 'edit'>('create');
  let quickAddTarget = $state<QuickAddTarget | null>(null);
  let editingRow = $state<LibraryEntityRow | null>(null);
  let pendingDeleteRow = $state<LibraryEntityRow | null>(null);
  let deleting = $state(false);
  let pendingMergeSourceRow = $state<LibraryEntityRow | null>(null);
  let pendingMergeTargetId = $state<string | null>(null);
  let merging = $state(false);
  let currentPage = $state(1);
  let itemsPerPage = $state(10);
  let previousPaginationResetKey = $state('');

  const query = $derived(settingsState.librarySearchQuery.trim().toLowerCase());

  const filteredManufacturers = $derived.by(() =>
    settingsState.libraryManufacturers.filter((row) =>
      `${row.name} ${row.countryCode ?? ''}`.toLowerCase().includes(query)
    )
  );

  const filteredSellers = $derived.by(() =>
    settingsState.librarySellers.filter((row) =>
      `${row.name} ${row.countryCode ?? ''}`.toLowerCase().includes(query)
    )
  );

  const mergeCandidates = $derived.by(() => {
    if (settingsState.libraryActiveTab === 'manufacturers') {
      return settingsState.libraryManufacturers;
    }
    return settingsState.librarySellers;
  });

  const visibleRows = $derived.by(() => {
    if (settingsState.libraryActiveTab === 'manufacturers') {
      return filteredManufacturers;
    }

    return filteredSellers;
  });

  const totalItems = $derived(visibleRows.length);
  const totalPages = $derived(Math.ceil(totalItems / itemsPerPage));
  const pageStart = $derived(totalItems === 0 ? 0 : (currentPage - 1) * itemsPerPage + 1);
  const pageEnd = $derived(totalItems === 0 ? 0 : Math.min(currentPage * itemsPerPage, totalItems));

  const paginatedRows = $derived.by(() =>
    visibleRows.slice((currentPage - 1) * itemsPerPage, currentPage * itemsPerPage)
  );

  const quickAddTitle = $derived.by(() => {
    if (quickFormIntent === 'edit') {
      if (quickAddTarget === 'manufacturer') return m.settings_library_edit_manufacturer_title();
      if (quickAddTarget === 'buyer') return m.settings_library_edit_buyer_title();
      return m.settings_library_edit_seller_title();
    }

    if (quickAddTarget === 'manufacturer') return m.settings_library_add_manufacturer_title();
    if (quickAddTarget === 'buyer') return m.settings_library_add_buyer_title();
    return m.settings_library_add_seller_title();
  });

  const quickSubmitLabel = $derived.by(() =>
    quickFormIntent === 'edit' ? m.settings_library_update_action() : m.quick_add_save()
  );

  const quickFormInitialValues = $derived.by(() => {
    if (!editingRow) {
      return {
        name: '',
        websiteUrl: '',
        countryCode: '',
        notes: ''
      };
    }

    return {
      name: editingRow.name,
      websiteUrl: editingRow.websiteUrl ?? '',
      countryCode: editingRow.countryCode ?? '',
      notes: ''
    };
  });

  const quickAddNames = $derived.by(() => {
    const editingId = editingRow?.id ?? null;

    if (quickAddTarget === 'manufacturer') {
      return settingsState.libraryManufacturers
        .filter((row) => row.id !== editingId)
        .map((row) => row.name);
    }

    const merged = [
      ...settingsState.librarySellers.filter((row) => row.id !== editingId).map((row) => row.name),
      ...settingsState.libraryBuyers.filter((row) => row.id !== editingId).map((row) => row.name)
    ];
    return [...new Set(merged)];
  });

  $effect(() => {
    const paginationResetKey = `${settingsState.libraryActiveTab}:${settingsState.librarySearchQuery}`;
    if (paginationResetKey !== previousPaginationResetKey) {
      previousPaginationResetKey = paginationResetKey;
      currentPage = 1;
    }
  });

  $effect(() => {
    if (totalPages > 0 && currentPage > totalPages) {
      currentPage = totalPages;
    }
  });

  function getCommandErrorMessage(error: CommandError): string {
    if ('DatabaseError' in error) return error.DatabaseError?.message ?? m.settings_load_failed();
    if ('NotFound' in error) return error.NotFound?.message ?? m.settings_load_failed();
    if ('PermissionDenied' in error)
      return error.PermissionDenied?.message ?? m.settings_load_failed();
    if ('BusinessRule' in error) return error.BusinessRule?.message ?? m.settings_load_failed();
    if ('Conflict' in error) return error.Conflict?.message ?? m.settings_load_failed();
    if ('Unknown' in error) return error.Unknown?.message ?? m.settings_load_failed();
    return m.settings_load_failed();
  }

  async function loadLibraryRows(): Promise<void> {
    settingsState.libraryLoading = true;
    settingsState.libraryError = null;

    const [manufacturerRes, sellerRes, buyerRes] = await Promise.all([
      getManufacturers(),
      getSellers(),
      getBuyers()
    ]);

    settingsState.setLibraryRows({
      manufacturers: manufacturerRes.status === 'ok' ? manufacturerRes.data : [],
      sellers: sellerRes.status === 'ok' ? sellerRes.data : [],
      buyers: buyerRes.status === 'ok' ? buyerRes.data : []
    });

    const firstError = [manufacturerRes, sellerRes, buyerRes].find(
      (result) => result.status === 'error'
    );
    if (firstError && firstError.status === 'error') {
      settingsState.libraryError = getCommandErrorMessage(firstError.error);
    }

    settingsState.libraryLoading = false;
  }

  function openQuickAdd(): void {
    quickFormIntent = 'create';
    editingRow = null;

    if (settingsState.libraryActiveTab === 'manufacturers') {
      quickAddTarget = 'manufacturer';
      return;
    }

    quickAddTarget = 'seller';
  }

  function closeQuickAdd(): void {
    quickAddTarget = null;
    editingRow = null;
    quickFormIntent = 'create';
  }

  function openQuickEdit(row: LibraryEntityRow): void {
    quickFormIntent = 'edit';
    editingRow = row;

    if (settingsState.libraryActiveTab === 'manufacturers') {
      quickAddTarget = 'manufacturer';
      return;
    }

    quickAddTarget = 'seller';
  }

  function toLibraryRow(entity: Manufacturer | Seller): LibraryEntityRow {
    if ('sellerType' in entity) {
      return {
        id: entity.id,
        name: entity.name,
        countryCode: entity.address?.country ?? null,
        websiteUrl: entity.websiteUrl ?? null,
        usageCount: 0,
        isSystemSeeded: false,
        seller: mapSellerToForm(entity)
      };
    }

    return {
      id: entity.id,
      name: entity.name,
      countryCode: entity.countryCode ?? null,
      websiteUrl: entity.websiteUrl ?? null,
      usageCount: 0,
      isSystemSeeded: false
    };
  }

  function handleQuickAddSuccess(entity: Manufacturer | Seller): void {
    const row = toLibraryRow(entity);

    if (quickAddTarget === 'manufacturer') {
      settingsState.upsertLibraryManufacturer(row);
      toaster.success(
        quickFormIntent === 'edit'
          ? m.settings_library_update_success_manufacturer({ name: row.name })
          : m.settings_library_create_success_manufacturer({ name: row.name })
      );
      closeQuickAdd();
      return;
    }

    settingsState.upsertCanonicalParty(row);

    if (quickFormIntent === 'edit') {
      if (quickAddTarget === 'buyer') {
        toaster.success(m.settings_library_update_success_buyer({ name: row.name }));
      } else {
        toaster.success(m.settings_library_update_success_seller({ name: row.name }));
      }
    } else if (quickAddTarget === 'buyer') {
      toaster.success(m.settings_library_create_success_buyer({ name: row.name }));
    } else {
      toaster.success(m.settings_library_create_success_seller({ name: row.name }));
    }

    closeQuickAdd();
  }

  function handleQuickAddError(message: string): void {
    toaster.signal(m.signal_toast_title(), {
      description:
        quickFormIntent === 'edit'
          ? m.settings_library_update_error({ message })
          : m.settings_library_create_error({ message })
    });
  }

  function openDeleteDialog(row: LibraryEntityRow): void {
    pendingDeleteRow = row;
  }

  function closeDeleteDialog(): void {
    if (deleting) {
      return;
    }
    pendingDeleteRow = null;
  }

  function toDeleteErrorMessage(error: CommandError): string {
    const source = getCommandErrorMessage(error);
    const lower = source.toLowerCase();

    if (lower.includes('protected')) {
      return m.settings_library_delete_error_protected();
    }

    if (lower.includes('in use')) {
      return m.settings_library_delete_error_in_use();
    }

    return m.settings_library_delete_error_generic({ message: source });
  }

  function openMergeDialog(row: LibraryEntityRow): void {
    pendingMergeSourceRow = row;
    pendingMergeTargetId = null;
  }

  function closeMergeDialog(): void {
    if (merging) {
      return;
    }
    pendingMergeSourceRow = null;
    pendingMergeTargetId = null;
  }

  function toMergeErrorMessage(error: CommandError): string {
    const source = getCommandErrorMessage(error);
    const lower = source.toLowerCase();

    if (lower.includes('protected')) {
      return m.settings_library_merge_error_protected();
    }

    return m.settings_library_merge_error_generic({ message: source });
  }

  async function handleMergeConfirm(): Promise<void> {
    if (!pendingMergeSourceRow || !pendingMergeTargetId) {
      return;
    }

    merging = true;

    const source = pendingMergeSourceRow;
    const targetId = pendingMergeTargetId;
    try {
      const result =
        settingsState.libraryActiveTab === 'manufacturers'
          ? await commands.mergeManufacturers({ sourceId: source.id, targetId })
          : await commands.mergeSellers({ sourceId: source.id, targetId });

      if (settingsState.libraryActiveTab === 'manufacturers') {
        settingsState.mergeLibraryManufacturer(source.id);
      } else {
        settingsState.mergeCanonicalParty(source.id);
      }

      toaster.success(
        m.settings_library_merge_success({
          source: source.name,
          count: result.relinkedCount
        })
      );

      // closeMergeDialog() does nothing while a merge is running
      merging = false;
      closeMergeDialog();
      await loadLibraryRows();
      return;
    } catch (error) {
      toaster.signal(m.signal_toast_title(), {
        description: toMergeErrorMessage(error as CommandError)
      });
      merging = false;
      return;
    }
  }

  async function handleDeleteConfirm(): Promise<void> {
    if (!pendingDeleteRow) {
      return;
    }

    deleting = true;

    const row = pendingDeleteRow;
    try {
      if (settingsState.libraryActiveTab === 'manufacturers') {
        await commands.deleteManufacturer(row.id);
      } else {
        await commands.deleteSeller(row.id);
      }

      if (settingsState.libraryActiveTab === 'manufacturers') {
        settingsState.removeLibraryManufacturer(row.id);
      } else {
        settingsState.removeCanonicalParty(row.id);
      }
      toaster.success(m.settings_library_delete_success({ name: row.name }));
      pendingDeleteRow = null;
      deleting = false;
      return;
    } catch (error) {
      toaster.signal(m.signal_toast_title(), {
        description: toDeleteErrorMessage(error as CommandError)
      });
      deleting = false;
      return;
    }
  }

  async function handleQuickSubmit(values: {
    name: string;
    websiteUrl: string;
    countryCode: string;
    notes: string;
  }): Promise<Manufacturer | Seller> {
    if (quickFormIntent !== 'edit' || !editingRow || !quickAddTarget) {
      throw new Error(m.settings_library_edit_error_missing_target());
    }

    if (quickAddTarget === 'manufacturer') {
      const result: unknown = await commands.updateManufacturer({
        id: editingRow.id,
        name: values.name.trim(),
        websiteUrl: values.websiteUrl.trim() || null,
        countryCode: values.countryCode.trim().toUpperCase() || null
      });
      if (
        result !== null &&
        typeof result === 'object' &&
        'status' in result &&
        result.status === 'error' &&
        'error' in result
      ) {
        throw result.error;
      }
      return result !== null &&
        typeof result === 'object' &&
        'status' in result &&
        result.status === 'ok' &&
        'data' in result
        ? (result.data as Manufacturer)
        : (result as Manufacturer);
    }

    // The update replaces the whole seller: start from the stored values the form doesn't show
    const payload = mapFormToUpdatePayload({
      sellerType: 'SHOP',
      ...editingRow.seller,
      id: editingRow.id,
      name: values.name.trim(),
      websiteUrl: values.websiteUrl.trim() || null,
      countryCode: values.countryCode.trim().toUpperCase() || null
    });

    const result: unknown = await commands.updateSeller(payload);
    if (
      result !== null &&
      typeof result === 'object' &&
      'status' in result &&
      result.status === 'error' &&
      'error' in result
    ) {
      throw result.error;
    }
    return result !== null &&
      typeof result === 'object' &&
      'status' in result &&
      result.status === 'ok' &&
      'data' in result
      ? (result.data as Seller)
      : (result as Seller);
  }

  onMount(() => {
    void loadLibraryRows();
  });
</script>

<section class="space-y-4" aria-label={m.settings_library_title()}>
  <div class="flex items-center justify-between gap-4">
    <p class="text-sm text-muted-foreground">{m.settings_library_subtitle()}</p>
    <Button variant="outline" onclick={openQuickAdd}>
      <Plus aria-hidden="true" />
      {m.settings_library_add_new()}
    </Button>
  </div>

  <EntitySearch
    value={settingsState.librarySearchQuery}
    onChange={(value) => settingsState.setLibrarySearchQuery(value)}
  />

  {#if settingsState.libraryError}
    <div
      class="flex flex-wrap items-center justify-between gap-4 rounded-lg border border-destructive/50 bg-destructive/10 p-4 text-sm"
      role="alert"
    >
      <p>{settingsState.libraryError}</p>
      <Button variant="outline" onclick={() => void loadLibraryRows()}>
        {m.errors_retry_page()}
      </Button>
    </div>
  {/if}

  {#if settingsState.libraryLoading && mergeCandidates.length === 0}
    <div class="space-y-3" role="status" aria-label={m.settings_loading()}>
      {#each { length: 6 }, i (i)}
        <Skeleton class="h-12 w-full" />
      {/each}
    </div>
  {:else}
    <EntityTabs
      activeTab={settingsState.libraryActiveTab}
      onTabChange={(tab) => settingsState.setLibraryTab(tab)}
      onEdit={openQuickEdit}
      onDelete={openDeleteDialog}
      onMerge={openMergeDialog}
      rows={paginatedRows}
      {totalItems}
      {totalPages}
      {pageStart}
      {pageEnd}
      {currentPage}
      onPageChange={(page) => (currentPage = page)}
    />
  {/if}
</section>

<MergeEntityDialog
  open={pendingMergeSourceRow !== null}
  sourceName={pendingMergeSourceRow?.name ?? ''}
  sourceId={pendingMergeSourceRow?.id ?? ''}
  options={mergeCandidates}
  targetId={pendingMergeTargetId}
  {merging}
  onTargetChange={(value) => {
    pendingMergeTargetId = value;
  }}
  onOpenChange={(next) => {
    if (!next) {
      closeMergeDialog();
    }
  }}
  onConfirm={handleMergeConfirm}
/>

<DeleteEntityDialog
  open={pendingDeleteRow !== null}
  entityName={pendingDeleteRow?.name ?? ''}
  linkedCount={pendingDeleteRow?.usageCount ?? 0}
  {deleting}
  onOpenChange={(next) => {
    if (!next) {
      closeDeleteDialog();
    }
  }}
  onConfirm={handleDeleteConfirm}
/>

<QuickAddShell open={quickAddTarget !== null} title={quickAddTitle} onDismiss={closeQuickAdd}>
  {#if quickAddTarget}
    <QuickAddEntityForm
      target={quickAddTarget}
      mode="FULL"
      existingNames={quickAddNames}
      initialValues={quickFormInitialValues}
      submitLabel={quickSubmitLabel}
      onSubmit={quickFormIntent === 'edit' ? handleQuickSubmit : undefined}
      onSuccess={handleQuickAddSuccess}
      onCancel={closeQuickAdd}
      onError={handleQuickAddError}
    />
  {/if}

  {#snippet footer()}
    <div class="text-xs text-muted-foreground">{m.quick_add_footer_hint()}</div>
  {/snippet}
</QuickAddShell>

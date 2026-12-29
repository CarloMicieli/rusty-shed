<script lang="ts">
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Tabs, TabsContent, TabsList, TabsTrigger } from '#lib/components/ui/tabs/index.ts';
  import type { LibraryEntityRow, LibraryTab } from '#lib/features/settings/library-types.ts';
  import EntityTable from './EntityTable.svelte';
  import EntityCards from './EntityCards.svelte';

  interface Props {
    activeTab: LibraryTab;
    onTabChange: (tab: LibraryTab) => void;
    onEdit: (row: LibraryEntityRow) => void;
    onDelete: (row: LibraryEntityRow) => void;
    onMerge: (row: LibraryEntityRow) => void;
    onToggleFavourite: (row: LibraryEntityRow) => void;
    /** Null when they could not be loaded */
    rows: LibraryEntityRow[] | null;
    totalItems: number;
    totalPages: number;
    pageStart: number;
    pageEnd: number;
    currentPage: number;
    onPageChange: (page: number) => void;
  }

  let {
    activeTab,
    onTabChange,
    onEdit,
    onDelete,
    onMerge,
    onToggleFavourite,
    rows,
    totalItems,
    totalPages,
    pageStart,
    pageEnd,
    currentPage,
    onPageChange
  }: Props = $props();

  const tabs = [
    { value: 'manufacturers', label: m.settings_library_tab_manufacturers() },
    { value: 'railwayCompanies', label: m.settings_library_tab_railway_companies() },
    { value: 'sellers', label: m.settings_library_tab_sellers() }
  ];
</script>

<Tabs value={activeTab} onValueChange={(value) => onTabChange(value as LibraryTab)} class="gap-4">
  <TabsList class="h-auto w-full p-1 sm:w-fit">
    {#each tabs as tab (tab.value)}
      <TabsTrigger
        value={tab.value}
        class="h-10 cursor-pointer px-4 text-muted-foreground data-[state=active]:text-foreground md:h-8"
      >
        {tab.label}
      </TabsTrigger>
    {/each}
  </TabsList>

  <TabsContent value={activeTab}>
    {#if rows?.length === 0}
      <p
        class="rounded-lg border border-dashed border-border py-10 text-center text-sm text-muted-foreground"
      >
        {m.settings_library_empty_state()}
      </p>
    {:else if rows}
      <div class="hidden md:block" data-layout="desktop">
        <EntityTable {rows} {onEdit} {onDelete} {onMerge} {onToggleFavourite} />
      </div>
      <div class="md:hidden" data-layout="mobile">
        <EntityCards {rows} {onEdit} {onDelete} {onMerge} {onToggleFavourite} />
      </div>

      <nav
        class="mt-4 flex items-center justify-between gap-4"
        aria-label={m.settings_library_pagination_aria()}
      >
        <p class="text-sm text-muted-foreground tabular-nums">
          {pageStart}–{pageEnd}
          {m.settings_library_pagination_of()}
          {totalItems}
        </p>
        {#if totalPages > 1}
          <div class="flex gap-2">
            <Button
              variant="outline"
              size="icon"
              aria-label={m.settings_library_pagination_previous_aria()}
              disabled={currentPage === 1}
              onclick={() => onPageChange(currentPage - 1)}
            >
              <ChevronLeft aria-hidden="true" />
            </Button>
            <Button
              variant="outline"
              size="icon"
              aria-label={m.settings_library_pagination_next_aria()}
              disabled={currentPage === totalPages}
              onclick={() => onPageChange(currentPage + 1)}
            >
              <ChevronRight aria-hidden="true" />
            </Button>
          </div>
        {/if}
      </nav>
    {/if}
  </TabsContent>
</Tabs>

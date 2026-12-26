<script lang="ts">
  import { onMount } from 'svelte';
  import { commands } from '#lib/bindings.ts';
  import type { PurchaseCurrencyStatus } from '#lib/bindings.ts';
  import { Button, PageHeader, Skeleton } from '#lib/components/index.ts';
  import { Tabs, TabsContent, TabsList, TabsTrigger } from '#lib/components/ui/tabs/index.ts';
  import SettingsForm from '#lib/components/SettingsForm.svelte';
  import CloudBackupSection from '#lib/features/cloud-backup/components/CloudBackupSection.svelte';
  import ExportArchiveSection from '#lib/features/backup/export/components/ExportArchiveSection.svelte';
  import LibrarySection from '#lib/features/settings/components/library/LibrarySection.svelte';
  import { collectionState } from '#lib/features/collection/CollectionState.svelte.ts';
  import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { isMobilePlatform } from '#lib/platform.ts';
  import {
    fetchSettings,
    getErrorMessage,
    normalizeError,
    saveSettings,
    type SettingsDto,
    type UpdateSettingsPayload
  } from '#lib/services/index.ts';
  import { getToastMessage } from '#lib/services/errors.ts';
  import { applyLanguage } from '#lib/stores/locale.svelte.ts';
  import { themeState } from '#lib/stores/themeStore.svelte.ts';
  import { toaster } from '#lib/toaster.ts';

  let settings = $state.raw<SettingsDto | null>(null);
  let loading = $state(true);
  let saving = $state(false);
  let error = $state<string | null>(null);
  let currencyStatus = $state.raw<PurchaseCurrencyStatus | null>(null);
  let converting = $state(false);
  let activeTab = $state('preferences');

  const tabs = [
    { value: 'preferences', label: m.settings_tab_preferences() },
    { value: 'library', label: m.settings_library_title() },
    { value: 'data', label: m.settings_tab_backup() }
  ];

  onMount(() => {
    void loadSettings();
    void loadCurrencyStatus();
  });

  async function loadCurrencyStatus() {
    try {
      currencyStatus = await commands.getPurchaseCurrencyStatus();
    } catch (err) {
      // The currency can still not be changed by mistake: saving checks it again
      console.error('[Settings] Failed to count the purchases:', err);
    }
  }

  async function handleConvert() {
    if (converting) return;
    converting = true;
    try {
      const { convertedCount, failedCount } = await commands.convertPurchases();
      if (convertedCount > 0) {
        toaster.success({ title: m.settings_currency_converted({ count: convertedCount }) });
        void collectionState.forceRefresh();
      }
      if (failedCount > 0) {
        toaster.signal(m.signal_toast_title(), {
          description: m.settings_currency_convert_failed({ count: failedCount })
        });
      }
      await loadCurrencyStatus();
    } catch (err) {
      console.error('[Settings] Failed to convert the purchases:', err);
      toaster.signal(m.signal_toast_title(), {
        description: getErrorMessage(normalizeError(err))
      });
    } finally {
      converting = false;
    }
  }

  async function loadSettings() {
    loading = true;
    const result = await fetchSettings();
    if (result.ok) {
      settings = result.data;
      error = null;
    } else {
      error = getToastMessage(result.error);
    }
    loading = false;
  }

  /** Tells whether the settings were saved */
  async function handleSubmit(payload: UpdateSettingsPayload): Promise<boolean> {
    saving = true;
    const result = await saveSettings(payload);
    if (result.ok) {
      settings = result.data;
      // Amounts, dates and lengths follow the shared settings
      settingsState.settings = result.data;
      await themeState.setTheme(result.data.theme);
      // Last, as a new language redraws the app, this page included
      await applyLanguage(result.data.language);
      toaster.success({ title: m.settings_saved_toast() });
    } else {
      toaster.signal(m.signal_toast_title(), { description: m.settings_update_failed() });
    }
    saving = false;
    return result.ok;
  }
</script>

<svelte:head>
  <title>{m.app_name()} | {m.app_settings()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div
    class="-mx-4 -mt-4 border-b border-border bg-card/50 px-4 py-3 md:px-6 md:py-4 lg:-mx-8 lg:-mt-8"
  >
    <PageHeader
      compact
      title={m.settings_heading()}
      subtitle={m.app_name()}
      description={m.settings_description()}
    />
  </div>

  <div class="pt-4 md:pt-6">
    <Tabs bind:value={activeTab} class="gap-4">
      <TabsList
        aria-label={m.settings_sections_label()}
        class="h-auto w-full justify-start gap-2 overflow-x-auto bg-transparent p-0.5"
      >
        {#each tabs as tab (tab.value)}
          <TabsTrigger
            value={tab.value}
            class="h-11 flex-none cursor-pointer border-border px-3 text-muted-foreground hover:text-foreground data-[state=active]:border-primary data-[state=active]:bg-primary/15 data-[state=active]:text-foreground data-[state=active]:shadow-none md:h-9"
          >
            {tab.label}
          </TabsTrigger>
        {/each}
      </TabsList>

      <TabsContent value="preferences">
        {#if loading}
          <div class="max-w-4xl space-y-4" role="status" aria-label={m.settings_loading()}>
            <Skeleton class="h-72 w-full" />
            <Skeleton class="h-56 w-full" />
          </div>
        {:else if error}
          <div
            class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
            role="alert"
          >
            <p class="font-semibold">{m.settings_load_failed()}</p>
            <p class="text-sm text-muted-foreground">{error}</p>
            <Button variant="outline" onclick={() => void loadSettings()}>
              {m.errors_retry_page()}
            </Button>
          </div>
        {:else if settings}
          <!-- Starts over from the saved values, so nothing is left marked as changed -->
          {#key settings}
            <SettingsForm
              {settings}
              {saving}
              {currencyStatus}
              {converting}
              onconvert={() => void handleConvert()}
              onsubmit={handleSubmit}
            />
          {/key}
        {/if}
      </TabsContent>

      <TabsContent value="library">
        <LibrarySection />
      </TabsContent>

      <TabsContent value="data" class="max-w-4xl space-y-4">
        <ExportArchiveSection />
        <!-- Google Drive backup works only on desktop -->
        {#if !isMobilePlatform()}
          <CloudBackupSection />
        {/if}
      </TabsContent>
    </Tabs>
  </div>
</div>

<script lang="ts">
  import { onMount } from 'svelte';
  import type { UpdateSettingsInput_Deserialize, UserSettings_Serialize } from '#lib/bindings.ts';
  import { Button, PageHeader, Skeleton } from '#lib/components/index.ts';
  import { Tabs, TabsContent, TabsList, TabsTrigger } from '#lib/components/ui/tabs/index.ts';
  import SettingsForm from '#lib/components/SettingsForm.svelte';
  import { CloudBackupSection, isCloudBackupAvailable } from '#lib/features/cloud-backup/index.ts';
  import { ExportArchiveSection } from '#lib/features/backup/index.ts';
  import {
    AboutSection,
    LibrarySection,
    PurchaseCurrencyState
  } from '#lib/features/settings/index.ts';
  import { getCollectionContext } from '#lib/features/collecting/index.ts';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import { applyLanguage } from '#lib/state/locale.svelte.ts';
  import { themeState } from '#lib/state/theme.svelte.ts';
  import { toaster } from '#lib/toaster.ts';

  const collectionState = getCollectionContext();
  const purchaseCurrency = new PurchaseCurrencyState();
  const drawers = getGlobalDrawers();

  let settings = $state.raw<UserSettings_Serialize | null>(null);
  let loading = $state(true);
  let saving = $state(false);
  let error = $state<string | null>(null);
  let activeTab = $state('preferences');

  const tabs = [
    { value: 'preferences', label: m.settings_tab_preferences() },
    { value: 'library', label: m.settings_library_title() },
    { value: 'data', label: m.settings_tab_backup() },
    { value: 'about', label: m.settings_tab_about() }
  ];

  onMount(() => {
    void loadSettings();
    void purchaseCurrency.load();
    return drawers.onSaved('purchase', () => void purchaseCurrency.load());
  });

  async function handleConvert() {
    if (purchaseCurrency.isConverting) return;
    const result = await purchaseCurrency.convert();
    if (!result.ok) {
      toaster.signal(m.signal_toast_title(), { description: getErrorMessage(result.error) });
      return;
    }

    const { convertedCount, failedCount } = result.data;
    if (convertedCount > 0) {
      toaster.success({ title: m.settings_currency_converted({ count: convertedCount }) });
      void collectionState.forceRefresh();
    }
    if (failedCount > 0) {
      toaster.signal(m.signal_toast_title(), {
        description: m.settings_currency_convert_failed({ count: failedCount })
      });
    }
  }

  async function loadSettings() {
    loading = true;
    const result = await settingsState.load();
    if (result.ok) {
      settings = result.data;
      error = null;
    } else {
      error = getErrorMessage(result.error);
    }
    loading = false;
  }

  /** Tells whether the settings were saved */
  async function handleSubmit(payload: UpdateSettingsInput_Deserialize): Promise<boolean> {
    saving = true;
    const result = await settingsState.update(payload);
    if (result.ok) {
      settings = result.data;
      themeState.apply(result.data.theme);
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
  <div class="-mx-8 -mt-8 border-b border-border bg-card/50 px-6 py-4 max-lg:hidden">
    <PageHeader
      title={m.settings_heading()}
      subtitle={m.app_name()}
      description={m.settings_description()}
    />
  </div>

  <div class="lg:pt-6">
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
              currencyStatus={purchaseCurrency.status}
              converting={purchaseCurrency.isConverting}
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
        {#if isCloudBackupAvailable()}
          <CloudBackupSection />
        {/if}
      </TabsContent>

      <TabsContent value="about" class="max-w-4xl">
        <AboutSection />
      </TabsContent>
    </Tabs>
    <p class="mt-8 max-w-4xl text-xs wrap-anywhere text-muted-foreground select-text">
      {m.settings_symbols_credit()}
    </p>
  </div>
</div>

<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import type { DatabaseFailure } from '#lib/state/startup.svelte.ts';
  import SignalFailureView from './SignalFailureView.svelte';

  interface Props {
    failure: DatabaseFailure;
    errorId: string;
    onReset: () => void;
  }

  const { failure, errorId, onReset }: Props = $props();

  const steps = $derived([
    m.database_failure_step_close(),
    m.database_failure_step_move(),
    m.database_failure_step_open(),
    m.database_failure_step_import({
      settings: m.app_settings(),
      tab: m.settings_tab_backup(),
      button: m.export_archive_import_button()
    })
  ]);
</script>

<SignalFailureView
  {errorId}
  moduleLabel={m.database_failure_module()}
  subtext={m.database_failure_subtext()}
  {onReset}
>
  <div class="flex w-full flex-col gap-6 text-sm text-foreground">
    <dl class="space-y-3">
      {#if failure.path}
        <div>
          <dt class="text-muted-foreground">{m.database_failure_file()}</dt>
          <dd class="font-mono break-all select-text">{failure.path}</dd>
        </div>
      {/if}
      <div>
        <dt class="text-muted-foreground">{m.database_failure_reason()}</dt>
        <dd class="font-mono break-words select-text">{failure.reason}</dd>
      </div>
    </dl>

    <section aria-labelledby="database-failure-restore">
      <h2 id="database-failure-restore" class="font-semibold">
        {m.database_failure_restore_title()}
      </h2>
      <ol class="mt-2 list-decimal space-y-1 pl-5">
        {#each steps as step (step)}
          <li>{step}</li>
        {/each}
      </ol>
      <p class="mt-3 text-muted-foreground">{m.database_failure_no_backup()}</p>
    </section>
  </div>
</SignalFailureView>

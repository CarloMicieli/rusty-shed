<script lang="ts">
  /** Asks to type a keyword before an archive takes the place of the current data. */
  import type { ImportPreviewResponse } from '#lib/bindings.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { Input } from '#lib/components/ui/input/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { recordCountLines, totalRecords } from '../utils/record-counts';

  interface Props {
    open: boolean;
    preview: ImportPreviewResponse;
    onConfirm: () => void;
  }

  let { open = $bindable(), preview, onConfirm }: Props = $props();

  const keyword = m.import_replace_confirm_keyword();
  let typed = $state('');
  const isConfirmed = $derived(typed.trim() === keyword);

  /** What the user has and the archive doesn't */
  const missingKinds = $derived(
    recordCountLines(preview.currentRecords)
      .filter(({ key }) => preview.totalRecords[key] === 0)
      .map(({ label }) => label)
      .join(', ')
  );

  function close() {
    open = false;
    typed = '';
  }

  function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    if (!isConfirmed) return;
    close();
    onConfirm();
  }
</script>

<AlertDialog.Root bind:open={() => open, (next) => !next && close()}>
  <AlertDialog.Content>
    <form class="grid gap-4" onsubmit={handleSubmit}>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.import_replace_confirm_title()}</AlertDialog.Title>
        <AlertDialog.Description>{m.import_replace_confirm_intro()}</AlertDialog.Description>
      </AlertDialog.Header>

      <ul
        class="list-outside list-disc space-y-1 rounded-md border border-destructive/50 bg-destructive/10 p-3 pl-7 text-sm"
      >
        <li>
          {m.import_replace_warning_count({
            count: regionalManager.formatNumber(totalRecords(preview.currentRecords))
          })}
        </li>
        {#if missingKinds}
          <li>{m.import_replace_warning_missing({ kinds: missingKinds })}</li>
        {/if}
        <li>{m.import_replace_warning_copy()}</li>
      </ul>

      <div class="space-y-2">
        <label for="replace-confirmation" class="block text-sm">
          {m.import_replace_confirm_prompt({ keyword })}
        </label>
        <Input id="replace-confirmation" bind:value={typed} autocomplete="off" />
      </div>

      <AlertDialog.Footer>
        <Button type="button" variant="outline" onclick={close}>{m.common_cancel()}</Button>
        <Button type="submit" variant="destructive" disabled={!isConfirmed}>
          {m.import_replace_button()}
        </Button>
      </AlertDialog.Footer>
    </form>
  </AlertDialog.Content>
</AlertDialog.Root>

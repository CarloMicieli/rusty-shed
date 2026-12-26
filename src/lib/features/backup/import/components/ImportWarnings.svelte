<script lang="ts">
  /** The warnings of an import, with the models that share a product code listed apart. */
  import type { ImportWarning } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import ImportIssueList from './ImportIssueList.svelte';

  interface Props {
    warnings: ImportWarning[];
  }

  const { warnings }: Props = $props();

  const models = (code: string) =>
    warnings
      .filter((warning) => warning.code === code)
      .map(({ message, context }) => ({ message: context ?? message }));

  const repeatedModels = $derived(models('repeated_model'));
  const sharedCodes = $derived(models('shared_product_code'));
  const others = $derived(
    warnings.filter(({ code }) => code !== 'repeated_model' && code !== 'shared_product_code')
  );
</script>

<ImportIssueList
  kind="warning"
  title={m.import_warning_repeated_models_title()}
  subtitle={m.import_warning_repeated_models_hint()}
  issues={repeatedModels}
/>
<ImportIssueList
  kind="warning"
  title={m.import_warning_shared_codes_title()}
  subtitle={m.import_warning_shared_codes_hint()}
  issues={sharedCodes}
/>
<ImportIssueList kind="warning" title={m.import_report_warnings_title()} issues={others} />

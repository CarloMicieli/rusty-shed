<script lang="ts">
  import { languageName, type ReferenceText } from '#lib/utils/localized-text.ts';

  interface Props {
    reference: ReferenceText;
  }

  const { reference }: Props = $props();
</script>

<div class="rounded-sm bg-muted/50 px-2 py-1.5 text-sm text-muted-foreground">
  <span class="block text-xs font-medium">{languageName(reference.lang)}</span>
  <p class="max-h-40 overflow-y-auto whitespace-pre-line" lang={reference.lang}>{reference.text}</p>
</div>

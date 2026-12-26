<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import { Input } from '#lib/components/ui/input/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    value: string;
    onChange: (value: string) => void;
  }

  let { value, onChange }: Props = $props();
</script>

<div class="relative">
  <Search
    size={16}
    aria-hidden="true"
    class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-muted-foreground"
  />
  <Input
    type="search"
    class="h-11 pl-9 md:h-9"
    placeholder={m.settings_library_search_placeholder()}
    aria-label={m.settings_library_search_placeholder()}
    {value}
    oninput={(event) => onChange(event.currentTarget.value)}
  />
</div>

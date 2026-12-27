type Module = typeof import('#lib/state/global-drawers.svelte.ts');

/**
 * For `vi.mock` of `global-drawers.svelte.ts`: pages get real drawers without a layout around
 * them, and tests can reach them. `setGlobalDrawers` replaces them.
 */
export async function withGlobalDrawers(importOriginal: () => Promise<Module>): Promise<Module> {
  const original = await importOriginal();
  let drawers = new original.GlobalDrawers();
  return {
    ...original,
    getGlobalDrawers: () => drawers,
    setGlobalDrawers: (next) => (drawers = next)
  };
}

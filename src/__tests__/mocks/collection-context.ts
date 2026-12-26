type Module = typeof import('#lib/features/collecting/CollectionState.svelte.ts');

/**
 * For `vi.mock` of `CollectionState.svelte.ts`: components get a real state without a layout around
 * them, so a test only has to mock the commands. `setCollectionContext` replaces it.
 */
export async function withCollectionContext(
  importOriginal: () => Promise<Module>
): Promise<Module> {
  const original = await importOriginal();
  let state = original.createCollectionState();
  return {
    ...original,
    getCollectionContext: () => state,
    setCollectionContext: (next) => (state = next)
  };
}

type Module = typeof import('#lib/features/prototypes/PrototypeLibrary.svelte.ts');

/**
 * For `vi.mock` of `PrototypeLibrary.svelte.ts`: components get a real library without a layout
 * around them, so a test only has to mock the commands. `setPrototypeLibrary` replaces it.
 */
export async function withPrototypeLibrary(importOriginal: () => Promise<Module>): Promise<Module> {
  const original = await importOriginal();
  let library = new original.PrototypeLibrary();
  return {
    ...original,
    getPrototypeLibrary: () => library,
    setPrototypeLibrary: (next) => (library = next)
  };
}

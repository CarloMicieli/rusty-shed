---
name: svelte-frontend
description: Use when creating, changing, reviewing or testing Svelte code in src/ - components, pages, drawers, forms, state classes, services, or their tests. Says which doc section to read for each task, and which shared components to reuse.
---

# Svelte frontend

`docs/frontend-architecture.md` is the authority on code, `docs/ux/design-system.md` on everything
visual. Both are long: find the section with `grep -n '^#'` and read only that one.

| Task                          | Read                                                         |
| ----------------------------- | ------------------------------------------------------------ |
| Service, state, errors        | `frontend-architecture.md` 4 to 8                            |
| Component or page             | `frontend-architecture.md` 9, and the component in `design-system.md` 5 |
| Drawer                        | `design-system.md` 5.5 and "Data Validation & Dirty State"   |
| Form                          | `frontend-architecture.md` 10, and the drawer sections above |
| Keyboard, contrast, motion    | `design-system.md` 6                                         |
| Tests                         | `docs/testing.md`                                            |

Where the code examples of `design-system.md` differ from the components in `src/lib/components/`,
follow the components.

## Svelte

- Look up syntax with the `svelte-mcp` server, and run its `svelte-autofixer` on every component you
  change. Without the server, use `pnpm dlx @sveltejs/mcp --help`.
- Use `{@attach}` instead of `use:` actions, and `<svelte:window>` or `<svelte:document>` instead of
  adding listeners in an effect.
- A `$derived` can be assigned to, and is worked out again when its sources change. This replaces
  most effects that copy a prop into state.

## Drawers and forms

- Build drawers from `#lib/components/drawer/index.ts`: `DrawerShell`, `DrawerHeader`, `DrawerForm`,
  `DrawerFooter` and the `Form…` fields. The shell already handles focus, Escape, the phone
  keyboard and unsaved changes, so don't write these again.
- `src/lib/features/wishlists/components/TrackPriceDrawer.svelte` is a complete Superforms example,
  with its schema in `src/lib/schemas/tracked-price-form.ts`.
- Before writing a schema, read the Rust `Args` struct of the command and repeat its rules.

## Tests

- `vi.clearAllMocks()` keeps implementations, so a mock that never resolves carries over to the next
  tests. Use `mockReturnValueOnce`, or set the resolved value again in `beforeEach`.
- A mock that never resolves is right for testing a loading state. Never await it, or content that
  needs it.
- `createRawSnippet` is for static children only. For children with state or events, write a small
  harness component.
- Don't put a `Proxy` in a mock: it conflicts with the proxies of Svelte. Use plain objects.

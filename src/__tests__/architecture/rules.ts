import { originsOf, type Import, type ImportGraph } from './imports';

export interface Rule {
  /** What the rule asks for, shown when it is broken */
  description: string;
  /** Finds what breaks the rule, as `file -> what it imports` */
  check: (graph: ImportGraph) => string[];
}

const BINDINGS = 'src/lib/bindings.ts';
const TAURI_ADAPTER = 'src/lib/shared/services/TauriAdapter.ts';
const ROOT_LAYOUT = 'src/routes/+layout.svelte';

/** They call a command by its name, so nothing checks the name, the arguments and the result */
const UNTYPED_CALLS = ['invoke', 'safeInvoke', 'invokeOrThrow', 'safeInvokeWithRetry'];
const LEGACY_MODULES = ['src/lib/services/tauri.ts', 'src/lib/services/errors.ts'];

/**
 * In a `services/` folder, but what components take from them only turns a value into a text. The
 * calls of the adapter are in `UNTYPED_CALLS`.
 */
const TEXT_HELPERS = [
  TAURI_ADAPTER,
  'src/lib/services/error-id.ts',
  'src/lib/services/module-label.ts',
  'src/lib/services/purchase-errors.ts'
];

const featureOf = (path: string) => /^src\/lib\/features\/([^/]+)\//.exec(path)?.[1];
const isPublicApi = (path: string) => /^src\/lib\/features\/[^/]+\/index\.ts$/.test(path);
const isService = (path: string) => path.startsWith('src/lib/') && path.includes('/services/');
/** Such as `tauri-logger.ts`: directly in `src/lib/`, or where the client starts */
const isAppAdapter = (path: string) =>
  /^src\/lib\/[^/]+\.ts$/.test(path) || path === 'src/hooks.client.ts';
const isShell = (path: string) =>
  path === ROOT_LAYOUT ||
  path.startsWith('src/lib/components/navigation/') ||
  /^src\/lib\/components\/(Bottom|Sidebar)Navigation\.svelte$/.test(path);

function imports(graph: ImportGraph): [string, Import][] {
  return [...graph].flatMap(([file, found]) => found.map((one): [string, Import] => [file, one]));
}

/** The features that each feature imports */
function featureGraph(graph: ImportGraph): Map<string, Set<string>> {
  const features = new Map<string, Set<string>>();
  for (const [file, { target }] of imports(graph)) {
    const from = featureOf(file);
    const to = target && featureOf(target);
    if (!from || !to || from === to) continue;
    features.set(from, (features.get(from) ?? new Set()).add(to));
  }
  return features;
}

function reaches(features: Map<string, Set<string>>, from: string, to: string): boolean {
  const seen = new Set<string>();
  const queue = [from];
  for (let feature = queue.pop(); feature !== undefined; feature = queue.pop()) {
    if (feature === to) return true;
    if (seen.has(feature)) continue;
    seen.add(feature);
    queue.push(...(features.get(feature) ?? []));
  }
  return false;
}

/** The rules of docs/frontend-architecture.md that can be told from the imports */
export const RULES = {
  tauriOnlyInServices: {
    description: 'Only services import `commands` and `@tauri-apps/*` (section 4)',
    check: (graph) =>
      imports(graph)
        .filter(
          ([file, { specifier, target, isType }]) =>
            !isType &&
            (target === BINDINGS || specifier.startsWith('@tauri-apps/')) &&
            !isService(file) &&
            !isAppAdapter(file)
        )
        .map(([file, { specifier, target }]) => `${file} -> ${target ? 'commands' : specifier}`)
  },
  sharedWithoutFeatures: {
    description: 'Shared folders do not import features, apart from the shell (section 4)',
    check: (graph) =>
      imports(graph)
        .filter(
          ([file, { target }]) =>
            file.startsWith('src/lib/') &&
            !featureOf(file) &&
            !isShell(file) &&
            target !== undefined &&
            featureOf(target) !== undefined
        )
        .map(([file, { target }]) => `${file} -> ${target}`)
  },
  featuresThroughIndex: {
    description: 'Other features and the shell import a feature through its `index.ts` (section 5)',
    check: (graph) =>
      imports(graph)
        .filter(([file, { target }]) => {
          const to = target && featureOf(target);
          if (!to || isPublicApi(target)) return false;
          return isShell(file) || (featureOf(file) !== undefined && featureOf(file) !== to);
        })
        .map(([file, { target }]) => `${file} -> ${target}`)
  },
  noFeatureCycles: {
    description: 'Features do not depend on each other in a circle (section 5)',
    check: (graph) => {
      const features = featureGraph(graph);
      return [...features].flatMap(([from, targets]) =>
        [...targets].filter((to) => reaches(features, to, from)).map((to) => `${from} -> ${to}`)
      );
    }
  },
  componentsWithoutServices: {
    description: 'Components and pages use state, not services (section 4)',
    check: (graph) =>
      imports(graph)
        .filter(([file, { isType }]) => file.endsWith('.svelte') && !isType)
        .flatMap(([file, found]) =>
          originsOf(graph, found)
            .filter((origin) => isService(origin) && !TEXT_HELPERS.includes(origin))
            .map((origin) => `${file} -> ${origin}`)
        )
  },
  noLegacyModules: {
    description:
      'No Svelte stores, commands called by name or old re-exports (sections 3, 6 and 7.1)',
    check: (graph) =>
      imports(graph).flatMap(([file, { specifier, target, names, isReexport }]) => {
        if (file === TAURI_ADAPTER || file === BINDINGS) return [];
        if (specifier === 'svelte/store') return [`${file} -> svelte/store`];
        if (target && LEGACY_MODULES.includes(target)) return [`${file} -> ${target}`];
        if (isReexport) return [];
        return names
          .filter((name) => UNTYPED_CALLS.includes(name))
          .map((name) => `${file} -> ${name}`);
      })
  }
} satisfies Record<string, Rule>;

export type RuleName = keyof typeof RULES;

/** What breaks a rule, each once and in order */
export function violationsOf(rule: RuleName, graph: ImportGraph): string[] {
  return [...new Set(RULES[rule].check(graph))].sort();
}

import { describe, expect, it } from 'vitest';
import { toImportGraph } from './imports';
import knownViolations from './known-violations.json';
import { RULES, violationsOf, type RuleName } from './rules';
import { readSources } from './sources';

const ruleNames = Object.keys(RULES) as RuleName[];

describe('the architecture of the frontend', () => {
  const graph = toImportGraph(readSources());

  // Without this, a new alias or extension would hide the imports from every rule
  it('finds the file of every import', () => {
    const lost = [...graph].flatMap(([file, found]) =>
      found
        .filter(({ specifier, target }) => !target && /^(#lib|\.)/.test(specifier))
        .filter(({ specifier }) => !/\/paraglide\/|\.(css|json)$/.test(specifier))
        .map(({ specifier }) => `${file} -> ${specifier}`)
    );

    expect(graph.size).toBeGreaterThan(0);
    expect(lost).toEqual([]);
  });

  it.each(ruleNames)('%s', (rule) => {
    const found = violationsOf(rule, graph);
    const known: string[] = knownViolations[rule];
    const added = found.filter((violation) => !known.includes(violation));
    const gone = known.filter((violation) => !found.includes(violation));

    expect(added, `${RULES[rule].description}. See docs/frontend-architecture.md`).toEqual([]);
    expect(gone, 'Corrected: remove these lines from known-violations.json').toEqual([]);
  });
});

describe('the rules', () => {
  /** Files that the invented sources can import */
  const files = {
    'src/lib/bindings.ts': '',
    'src/lib/shared/services/TauriAdapter.ts': '',
    'src/lib/features/depot/index.ts':
      "export { DepotState } from './DepotState.svelte';\n" +
      "export { getDepot } from './services/DepotService';",
    'src/lib/features/depot/DepotState.svelte.ts': '',
    'src/lib/features/depot/services/DepotService.ts': '',
    'src/lib/features/budget/index.ts': ''
  };
  const script = (code: string) => `<script lang="ts">\n${code}\n</script>\n<p>Text</p>`;

  const STATE = 'src/lib/features/budget/BudgetState.svelte.ts';
  const SERVICE = 'src/lib/features/budget/services/BudgetService.ts';
  const COMPONENT = 'src/lib/features/budget/components/Budget.svelte';
  const PAGE = 'src/routes/depot/+page.svelte';
  const SHARED = 'src/lib/utils/totals.ts';
  const SHELL = 'src/lib/components/SidebarNavigation.svelte';

  const cases: [RuleName, 'refuses' | 'accepts', string, string][] = [
    ['tauriOnlyInServices', 'refuses', STATE, "import { commands } from '#lib/bindings.ts';"],
    [
      'tauriOnlyInServices',
      'refuses',
      COMPONENT,
      "import { type Currency, commands } from '../../../bindings';"
    ],
    ['tauriOnlyInServices', 'refuses', PAGE, "import { open } from '@tauri-apps/plugin-dialog';"],
    ['tauriOnlyInServices', 'refuses', SHARED, "const api = await import('@tauri-apps/api/core');"],
    ['tauriOnlyInServices', 'accepts', SERVICE, "import { commands } from '#lib/bindings.ts';"],
    ['tauriOnlyInServices', 'accepts', STATE, "import type { Currency } from '#lib/bindings.ts';"],
    ['tauriOnlyInServices', 'accepts', STATE, "import { type Currency } from '#lib/bindings.ts';"],
    [
      'tauriOnlyInServices',
      'accepts',
      'src/lib/tauri-logger.ts',
      "import { info } from '@tauri-apps/plugin-log';"
    ],

    [
      'sharedWithoutFeatures',
      'refuses',
      SHARED,
      "import { DepotState } from '#lib/features/depot/index.ts';"
    ],
    [
      'sharedWithoutFeatures',
      'refuses',
      SHARED,
      "import type { DepotState } from '../features/depot';"
    ],
    [
      'sharedWithoutFeatures',
      'accepts',
      SHELL,
      "import { DepotState } from '#lib/features/depot/index.ts';"
    ],
    ['sharedWithoutFeatures', 'accepts', SHARED, "import type { Currency } from '../bindings';"],

    [
      'featuresThroughIndex',
      'refuses',
      STATE,
      "import { DepotState } from '#lib/features/depot/DepotState.svelte.ts';"
    ],
    [
      'featuresThroughIndex',
      'refuses',
      SHELL,
      "import { DepotState } from '../features/depot/DepotState.svelte.js';"
    ],
    [
      'featuresThroughIndex',
      'accepts',
      STATE,
      "import { DepotState } from '#lib/features/depot/index.ts';"
    ],
    [
      'featuresThroughIndex',
      'accepts',
      PAGE,
      "import { DepotState } from '#lib/features/depot/DepotState.svelte.ts';"
    ],

    [
      'componentsWithoutServices',
      'refuses',
      PAGE,
      "import { getDepot } from '#lib/features/depot/services/DepotService.ts';"
    ],
    // The public API of a feature doesn't hide the service
    [
      'componentsWithoutServices',
      'refuses',
      COMPONENT,
      "import { getDepot } from '#lib/features/depot/index.ts';"
    ],
    [
      'componentsWithoutServices',
      'accepts',
      COMPONENT,
      "import { DepotState } from '#lib/features/depot/index.ts';"
    ],
    [
      'componentsWithoutServices',
      'accepts',
      STATE,
      "import { getDepot } from '#lib/features/depot/services/DepotService.ts';"
    ],

    ['noLegacyModules', 'refuses', STATE, "import { writable } from 'svelte/store';"],
    [
      'noLegacyModules',
      'refuses',
      SERVICE,
      "import { safeInvoke as call } from '#lib/shared/services/TauriAdapter.ts';"
    ],
    ['noLegacyModules', 'refuses', SERVICE, "import { invoke } from '@tauri-apps/api/core';"],
    [
      'noLegacyModules',
      'accepts',
      SERVICE,
      "import { normalizeError } from '#lib/shared/services/TauriAdapter.ts';"
    ]
  ];

  it.each(cases)('%s %s, in %s: %s', (rule, verdict, file, code) => {
    const source = file.endsWith('.svelte') ? script(code) : code;
    const found = violationsOf(rule, toImportGraph({ ...files, [file]: source }));

    expect(found).toHaveLength(verdict === 'refuses' ? 1 : 0);
  });

  it('noFeatureCycles refuses a circle of any length, and accepts one direction', () => {
    const importing = (feature: string) => `import '#lib/features/${feature}/index.ts';`;
    const line = {
      'src/lib/features/a/index.ts': importing('b'),
      'src/lib/features/b/index.ts': importing('c'),
      'src/lib/features/c/index.ts': ''
    };
    expect(violationsOf('noFeatureCycles', toImportGraph(line))).toEqual([]);

    const circle = { ...line, 'src/lib/features/c/index.ts': importing('a') };
    expect(violationsOf('noFeatureCycles', toImportGraph(circle))).toEqual([
      'a -> b',
      'b -> c',
      'c -> a'
    ]);
  });
});

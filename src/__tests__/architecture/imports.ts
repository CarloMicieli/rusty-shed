import ts from 'typescript';

export interface Import {
  specifier: string;
  /** The file it leads to; missing for a package and for generated code */
  target?: string;
  /** What is imported by name; `*` for the whole module */
  names: string[];
  /** Only types, which are gone at runtime */
  isType: boolean;
  /** `export … from` instead of `import` */
  isReexport: boolean;
}

/** The imports of each file, by its path from the root of the repository */
export type ImportGraph = Map<string, Import[]>;

/** The files that a path can lead to. TypeScript lets `.js` stand for a `.ts` file. */
const candidatesFor = (path: string) => [
  path,
  `${path}.ts`,
  `${path}/index.ts`,
  path.replace(/\.js$/, '.ts')
];

function scriptsOf(path: string, source: string): string {
  if (!path.endsWith('.svelte')) return source;
  return [...source.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/g)]
    .map(([, script]) => script)
    .join('\n');
}

function resolvePath(from: string, specifier: string): string | undefined {
  if (specifier.startsWith('#lib/')) return `src/lib/${specifier.slice('#lib/'.length)}`;
  if (specifier === '#lib') return 'src/lib/index.ts';
  if (!specifier.startsWith('.')) return undefined;

  const parts = from.split('/').slice(0, -1);
  for (const part of specifier.split('/')) {
    if (part === '..') parts.pop();
    else if (part !== '.') parts.push(part);
  }
  return parts.join('/');
}

function readImports(path: string, source: string): Import[] {
  const found: Import[] = [];
  const add = (specifier: ts.Node | undefined, names: string[], isType: boolean, re = false) => {
    if (specifier && ts.isStringLiteralLike(specifier)) {
      found.push({ specifier: specifier.text, names, isType, isReexport: re });
    }
  };

  const visit = (node: ts.Node): void => {
    if (ts.isImportDeclaration(node)) {
      const clause = node.importClause;
      const bindings = clause?.namedBindings;
      const elements = bindings && ts.isNamedImports(bindings) ? [...bindings.elements] : [];
      const values = elements.filter((element) => !element.isTypeOnly);
      const isWhole = !clause || clause.name || (bindings && ts.isNamespaceImport(bindings));
      const kept = values.length > 0 ? values : elements;
      add(
        node.moduleSpecifier,
        isWhole ? ['*'] : kept.map((element) => (element.propertyName ?? element.name).text),
        clause?.isTypeOnly === true || (!isWhole && values.length === 0)
      );
    } else if (ts.isExportDeclaration(node)) {
      const clause = node.exportClause;
      const elements = clause && ts.isNamedExports(clause) ? [...clause.elements] : [];
      const isType =
        node.isTypeOnly || (elements.length > 0 && elements.every((element) => element.isTypeOnly));
      add(
        node.moduleSpecifier,
        elements.length > 0
          ? elements.map((element) => (element.propertyName ?? element.name).text)
          : ['*'],
        isType,
        true
      );
    } else if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) {
      add(node.arguments[0], ['*'], false);
    } else if (ts.isImportTypeNode(node) && ts.isLiteralTypeNode(node.argument)) {
      add(node.argument.literal, ['*'], true);
    }
    ts.forEachChild(node, visit);
  };
  visit(ts.createSourceFile(path, scriptsOf(path, source), ts.ScriptTarget.Latest));
  return found;
}

/** Reads the imports of the given sources, which are named by their path */
export function toImportGraph(sources: Record<string, string>): ImportGraph {
  const files = new Set(Object.keys(sources));
  return new Map(
    Object.entries(sources).map(([path, source]) => [
      path,
      readImports(path, source).map((found) => {
        const wanted = resolvePath(path, found.specifier);
        const target = wanted && candidatesFor(wanted).find((name) => files.has(name));
        return { ...found, target };
      })
    ])
  );
}

/** The files where the imported names come from, looking through the `index.ts` files between */
export function originsOf(graph: ImportGraph, found: Import): string[] {
  if (!found.target) return [];
  const origins = new Set<string>();
  const seen = new Set<string>();

  const follow = (file: string, name: string) => {
    if (seen.has(`${file} ${name}`)) return;
    seen.add(`${file} ${name}`);
    const next = (graph.get(file) ?? []).filter(
      ({ target, isReexport, isType, names }) =>
        target && isReexport && !isType && (name === '*' || names.includes(name))
    );
    if (next.length === 0 || name === '*') origins.add(file);
    for (const { target } of next) if (target) follow(target, name);
  };
  for (const name of found.names) follow(found.target, name);
  return [...origins];
}

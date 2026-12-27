import prettier from 'eslint-config-prettier';
import { fileURLToPath } from 'node:url';
import { includeIgnoreFile } from '@eslint/compat';
import js from '@eslint/js';
import svelte from 'eslint-plugin-svelte';
import { defineConfig } from 'eslint/config';
import globals from 'globals';
import ts from 'typescript-eslint';

const gitignorePath = fileURLToPath(new URL('./.gitignore', import.meta.url));

const allowDefaultProject = [
  'eslint.config.js',
  'vitest.config.ts',
  'wdio.conf.js',
  'scripts/*.mjs',
  'tools/*.js'
];

export default defineConfig(
  includeIgnoreFile(gitignorePath),
  {
    // Ignore auto-generated Tauri bindings and build output
    ignores: [
      '.svelte-kit/**',
      'eslint.config.js',
      'src/lib/bindings.ts',
      'build/**',
      'specs/**',
      'src/lib/paraglide/server.js',
      'src/lib/paraglide/messages.js',
      'src/lib/paraglide/registry.js',
      'src/lib/paraglide/runtime.js',
      'src/lib/paraglide/runtime.d.ts',
      'src/lib/paraglide/messages/**',
      'src/paraglide/messages.js',
      'src/paraglide/registry.js',
      'src/paraglide/runtime.js',
      'src/paraglide/server.js',
      'src/paraglide/messages/**'
    ]
  },
  js.configs.recommended,
  ...ts.configs.recommended,
  ...svelte.configs.recommended,
  prettier,
  ...svelte.configs.prettier,
  {
    languageOptions: {
      globals: { ...globals.browser, ...globals.node },
      parserOptions: {
        // projectService: true is the modern way to handle type-aware linting
        projectService: {
          allowDefaultProject
        },
        extraFileExtensions: ['.svelte']
      }
    },

    rules: {
      // typescript-eslint strongly recommend that you do not use the no-undef lint rule on TypeScript projects.
      // see: https://typescript-eslint.io/troubleshooting/faqs/eslint/#i-get-errors-from-the-no-undef-rule-about-global-variables-not-being-defined-even-though-there-are-no-typescript-errors
      'no-undef': 'off',
      // Disable for Tauri apps where base path handling is not needed
      'svelte/no-navigation-without-resolve': 'off',
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/no-unsafe-assignment': 'error',
      '@typescript-eslint/no-unsafe-member-access': 'error',
      '@typescript-eslint/no-unsafe-call': 'error',
      '@typescript-eslint/no-unsafe-return': 'error',
      // Allow unused variables that start with _
      '@typescript-eslint/no-unused-vars': [
        'error',
        { argsIgnorePattern: '^_', varsIgnorePattern: '^_' }
      ]
    }
  },
  {
    files: ['**/*.svelte', '**/*.svelte.ts', '**/*.svelte.js'],

    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject
        },
        extraFileExtensions: ['.svelte'],
        parser: ts.parser
      }
    }
  },
  {
    // ESLint doesn't know the types that a component exports, nor those of the snippets of a
    // generic one, and takes them for `any`. svelte-check does know them.
    files: ['**/*.svelte'],

    rules: {
      '@typescript-eslint/no-unsafe-assignment': 'off',
      '@typescript-eslint/no-unsafe-member-access': 'off',
      '@typescript-eslint/no-unsafe-call': 'off',
      '@typescript-eslint/no-unsafe-return': 'off'
    }
  },
  {
    files: ['**/__tests__/**', '**/*.test.ts', '**/*.test.svelte', '**/*.spec.ts'],

    rules: {
      '@typescript-eslint/no-explicit-any': 'off',
      '@typescript-eslint/no-unsafe-assignment': 'off',
      '@typescript-eslint/no-unsafe-member-access': 'off',
      '@typescript-eslint/no-unsafe-call': 'off',
      '@typescript-eslint/no-unsafe-return': 'off'
    }
  },
  {
    files: ['**/*.d.ts'],

    rules: {
      '@typescript-eslint/no-unsafe-return': 'off'
    }
  },
  {
    files: ['src/lib/shared/**/*.ts', 'src/lib/shared/**/*.svelte'],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          // The patterns have the syntax of .gitignore, where a `#` at the start is a comment
          patterns: ['\\#lib/features/**', '../features/**', '../../features/**']
        }
      ]
    }
  },
  {
    files: ['src/lib/features/**/*.ts', 'src/lib/features/**/*.svelte'],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            '\\#lib/features/*/components/**',
            '\\#lib/features/*/services/**',
            '\\#lib/features/*/domain/**'
          ]
        }
      ]
    }
  },
  {
    files: ['wdio.conf.js', 'test/e2e/**/*.js'],

    rules: {
      '@typescript-eslint/no-explicit-any': 'off',
      '@typescript-eslint/no-unsafe-assignment': 'off',
      '@typescript-eslint/no-unsafe-member-access': 'off',
      '@typescript-eslint/no-unsafe-call': 'off',
      '@typescript-eslint/no-unsafe-return': 'off'
    }
  },
  {
    files: ['tools/**'],

    rules: {
      '@typescript-eslint/no-explicit-any': 'off',
      '@typescript-eslint/no-unsafe-assignment': 'off',
      '@typescript-eslint/no-unsafe-member-access': 'off',
      '@typescript-eslint/no-unsafe-call': 'off',
      '@typescript-eslint/no-unsafe-return': 'off'
    }
  }
);

import { setContext, getContext } from 'svelte';
import type {
  RecordCounts,
  ImportValidationError,
  ImportWarning,
  ImportPreviewResponse,
  ImportResultResponse
} from '#lib/bindings.ts';
import type { NormalizedError } from '#lib/shared/domain/index.ts';
import {
  analyzeImportPackage,
  cancelImportSession,
  executeImport,
  getImportPreview
} from './services/import.service';
import type { ImportProgress } from './types';
import * as m from '#lib/paraglide/messages.js';

const IMPORT_CONTEXT_KEY = Symbol('import-controller');

/** What went wrong for the user, with what the backend tells, such as the record that is wrong */
function importErrorMessage(error: NormalizedError): string {
  // The archive comes from a version of the app that wrote another format
  if (error.fields && 'version' in error.fields) return m.import_error_unsupported_version();
  const summary = errorSummary(error);
  // Only errors of the backend have an id, and those of a validation have no message of their own
  return error.errorId && error.kind !== 'validation' ? `${summary} (${error.message})` : summary;
}

function errorSummary({ kind }: NormalizedError): string {
  if (kind === 'not_found') return m['import.error.manifestMissing']();
  if (kind === 'database') return m['import.error.importFailed']();
  return m['import.error.analyzeFailed']();
}

export class ImportController {
  sessionId = $state<string | null>(null);
  recordCounts = $state<RecordCounts | null>(null);
  errors = $state<ImportValidationError[]>([]);
  warnings = $state<ImportWarning[]>([]);
  progress = $state<ImportProgress | null>(null);
  preview = $state<ImportPreviewResponse | null>(null);
  result = $state<ImportResultResponse | null>(null);
  canImport = $state(false);
  isLoading = $state(false);
  fatalError = $state<string | null>(null);

  async analyzePackage(filePath: string) {
    this.fatalError = null;
    this.isLoading = true;
    const result = await analyzeImportPackage(filePath);
    if (result.ok) {
      this.sessionId = result.data.sessionId;
      this.recordCounts = result.data.recordCounts;
      this.canImport = result.data.validationStatus === 'valid';
    } else {
      this.#fail('analyze the package', result.error);
    }
    this.isLoading = false;
  }

  async getPreview() {
    if (!this.sessionId) return;

    this.isLoading = true;
    const result = await getImportPreview(this.sessionId);
    if (result.ok) {
      this.preview = result.data;
      this.errors = result.data.errors;
      this.warnings = result.data.warnings;
      this.canImport = result.data.canImport;
    } else {
      this.#fail('get the preview', result.error);
      this.sessionId = null;
    }
    this.isLoading = false;
  }

  async executeImport() {
    if (!this.sessionId) return;

    this.isLoading = true;
    const result = await executeImport(this.sessionId);
    if (result.ok) {
      this.result = result.data;
      this.warnings = result.data.warnings;
      this.canImport = false;
    } else {
      this.#fail('execute the import', result.error);
      this.sessionId = null;
      this.preview = null;
    }
    this.isLoading = false;
  }

  async cancelSession() {
    if (!this.sessionId) return;

    const result = await cancelImportSession(this.sessionId);
    if (!result.ok) console.error('Failed to cancel the session:', result.error);
    this.reset();
  }

  #fail(action: string, error: NormalizedError) {
    console.error(`Failed to ${action}:`, error);
    this.fatalError = importErrorMessage(error);
  }

  reset() {
    this.sessionId = null;
    this.recordCounts = null;
    this.errors = [];
    this.warnings = [];
    this.progress = null;
    this.preview = null;
    this.result = null;
    this.canImport = false;
    this.isLoading = false;
    this.fatalError = null;
  }
}

export function createImportController() {
  return new ImportController();
}

export function setImportContext(controller: ImportController) {
  setContext(IMPORT_CONTEXT_KEY, controller);
}

export function getImportContext(): ImportController {
  return getContext(IMPORT_CONTEXT_KEY);
}

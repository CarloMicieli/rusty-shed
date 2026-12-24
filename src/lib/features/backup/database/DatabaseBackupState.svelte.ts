export type DatabaseBackupState = {
  isExporting: boolean;
  isOperationInProgress: boolean;
  error: string | null;
};

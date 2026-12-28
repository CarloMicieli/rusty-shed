/**
 * Application Store - Runes-based singleton
 * Manages global application state (version, etc.)
 */

class AppStateClass {
  version = $state<string>('');

  setVersion(v: string): void {
    this.version = v;
  }
}

// Singleton instance
export const appState = new AppStateClass();

/**
 * Theme Store - Runes-based singleton
 * Manages theme preference and resolution
 *
 * State:
 * - current: User's stored theme preference ('steampunk-light', 'steampunk-dark', 'system')
 * - resolved: Actual theme applied after resolving 'system' preference ('light', 'dark')
 * - isLoading: True during initial settings load from Tauri
 *
 * Feature: 011-steampunk-theme
 */

import type { ThemeValue } from '#lib/types/theme.ts';
import type { UpdateSettingsInput, UserSettings } from '#lib/bindings.ts';

export interface ThemeState {
  current: ThemeValue;
  resolved: 'light' | 'dark';
  isLoading: boolean;
}

class ThemeStateClass {
  current = $state<ThemeValue>('system');
  resolved = $state<'light' | 'dark'>('dark');
  isLoading = $state<boolean>(true);

  private mediaQuery: MediaQueryList | null = null;
  private mediaQueryListener: ((e: MediaQueryListEvent) => void) | null = null;

  /**
   * Initialize theme from Tauri settings and detect system preference
   */
  async initializeFromSettings(): Promise<void> {
    try {
      // Import commands from generated bindings
      const { commands } = await import('#lib/bindings.ts');
      const result: unknown = await commands.getSettings();
      if (
        result !== null &&
        typeof result === 'object' &&
        'status' in result &&
        result.status === 'error'
      ) {
        throw new Error('Failed to get settings');
      }
      const settings: UserSettings =
        result !== null &&
        typeof result === 'object' &&
        'status' in result &&
        result.status === 'ok' &&
        'data' in result
          ? (result.data as UserSettings)
          : (result as UserSettings);
      const theme = settings.theme ?? 'system';
      const resolved = resolveTheme(theme);
      this.current = theme;
      this.resolved = resolved;
      this.isLoading = false;

      // Apply to DOM
      applyTheme(resolved);

      // Listen for system theme changes if 'system' mode
      if (theme === 'system') {
        this.setupSystemThemeListener();
      }
    } catch (error) {
      console.error('Failed to initialize theme:', error);
      // Fall back to dark theme
      this.isLoading = false;
      this.resolved = 'dark';
      applyTheme('dark');
    }
  }

  /**
   * Set user's theme preference and persist to Tauri settings
   */
  async setTheme(theme: ThemeValue): Promise<void> {
    try {
      const { commands } = await import('#lib/bindings.ts');
      await commands.getSettings();

      const updatePayload: UpdateSettingsInput = { theme };
      const result: unknown = await commands.updateSettings(updatePayload);
      if (
        result !== null &&
        typeof result === 'object' &&
        'status' in result &&
        result.status === 'error'
      ) {
        throw new Error('Failed to update settings');
      }
      const updated: UserSettings =
        result !== null &&
        typeof result === 'object' &&
        'status' in result &&
        result.status === 'ok' &&
        'data' in result
          ? (result.data as UserSettings)
          : (result as UserSettings);
      this.preview(updated.theme ?? theme);
    } catch (error) {
      console.error('Failed to set theme:', error);
    }
  }

  /**
   * Show a theme without saving it
   */
  preview(theme: ThemeValue): void {
    this.current = theme;
    this.resolved = resolveTheme(theme);
    applyTheme(this.resolved);

    // Follow the system only in system mode
    if (theme === 'system') {
      this.setupSystemThemeListener();
    } else {
      this.cleanupSystemThemeListener();
    }
  }

  /**
   * Get current state synchronously (for emergency use only)
   */
  getState(): ThemeState {
    return {
      current: this.current,
      resolved: this.resolved,
      isLoading: this.isLoading
    };
  }

  private setupSystemThemeListener(): void {
    if (typeof window === 'undefined') return;
    if (this.mediaQuery) return; // Already listening

    this.mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');

    this.mediaQueryListener = (e: MediaQueryListEvent) => {
      if (this.current === 'system') {
        const resolved = e.matches ? 'dark' : 'light';
        applyTheme(resolved);
        this.resolved = resolved;
      }
    };

    this.mediaQuery.addEventListener('change', this.mediaQueryListener);
  }

  private cleanupSystemThemeListener(): void {
    if (this.mediaQuery && this.mediaQueryListener) {
      this.mediaQuery.removeEventListener('change', this.mediaQueryListener);
      this.mediaQuery = null;
      this.mediaQueryListener = null;
    }
  }
}

/**
 * Resolve 'system' preference to actual 'light' or 'dark' theme
 */
function resolveTheme(theme: ThemeValue): 'light' | 'dark' {
  if (theme !== 'system') {
    return theme === 'steampunk-light' ? 'light' : 'dark';
  }

  // Detect system preference
  if (typeof window === 'undefined') {
    return 'dark'; // SSR fallback
  }

  const darkMode = window.matchMedia('(prefers-color-scheme: dark)').matches;
  return darkMode ? 'dark' : 'light';
}

/**
 * Apply resolved theme to DOM
 */
function applyTheme(resolved: 'light' | 'dark'): void {
  if (typeof document === 'undefined') return;

  const themeValue = resolved === 'light' ? 'steampunk-light' : 'steampunk-dark';
  document.body.dataset.theme = themeValue;
  // The theme starts at the body: this is for what the browser draws around it
  document.documentElement.style.colorScheme = resolved;
}

/**
 * Public theme store singleton
 */
export const themeState = new ThemeStateClass();

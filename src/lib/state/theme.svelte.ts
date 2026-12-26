import type { AppTheme } from '#lib/bindings.ts';

type ResolvedTheme = 'light' | 'dark';

const DARK_SYSTEM = '(prefers-color-scheme: dark)';

/** The theme on screen. The one that the user chose is saved with the settings. */
class ThemeState {
  current = $state<AppTheme>('system');
  /** What `current` stands for, as `system` follows the operating system */
  resolved = $state<ResolvedTheme>('dark');

  #systemTheme: MediaQueryList | null = null;

  /** Shows a theme, without saving it */
  apply(theme: AppTheme): void {
    this.current = theme;
    if (theme === 'system') {
      this.#followSystem();
    } else {
      this.#stopFollowingSystem();
      this.#show(theme === 'steampunk-light' ? 'light' : 'dark');
    }
  }

  #followSystem(): void {
    if (!this.#systemTheme) {
      this.#systemTheme = window.matchMedia(DARK_SYSTEM);
      this.#systemTheme.addEventListener('change', this.#showSystemTheme);
    }
    this.#showSystemTheme();
  }

  #stopFollowingSystem(): void {
    this.#systemTheme?.removeEventListener('change', this.#showSystemTheme);
    this.#systemTheme = null;
  }

  #showSystemTheme = (): void => {
    this.#show(this.#systemTheme?.matches ? 'dark' : 'light');
  };

  #show(resolved: ResolvedTheme): void {
    this.resolved = resolved;
    document.body.dataset.theme = resolved === 'light' ? 'steampunk-light' : 'steampunk-dark';
    // The theme starts at the body: this is for what the browser draws around it
    document.documentElement.style.colorScheme = resolved;
  }
}

export const themeState = new ThemeState();

// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
import type { DndEvent } from 'svelte-dnd-action';

declare global {
  namespace App {
    // interface Error {}
    // interface Locals {}
    // interface PageData {}
    // interface PageState {}
    // interface Platform {}
  }
}

// The events of svelte-dnd-action, which are not typed when its actions are attachments
declare module 'svelte/elements' {
  // An interface only merges with one that has the same type parameters
  // eslint-disable-next-line @typescript-eslint/no-unused-vars
  export interface HTMLAttributes<T extends EventTarget> {
    onconsider?(event: CustomEvent<DndEvent>): void;
    onfinalize?(event: CustomEvent<DndEvent>): void;
  }
}

export {};

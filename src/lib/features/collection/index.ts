/**
 * Collection Feature - Public API
 *
 * This module exports the public interface for the collection feature.
 */

// Components
export { default as CollectionDashboard } from './CollectionDashboard.svelte';

// Domain
export { createEmptyFilterState, hasActiveFilters, type FilterState } from './domain/FilterState';

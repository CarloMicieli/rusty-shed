-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- Migration 0013: Add Unique and Composite Indexes
-- Purpose: Enforce uniqueness constraints and optimize composite queries
-- Impact: Prevents duplicate default wishlists, ensures consistent formation ordering

-- Domain Rules:
-- 1. Only ONE wishlist can have is_default = 1 at a time
-- 2. Formation elements must have unique (formation_id, position_order) pairs
--    so positions are contiguous and prevent accidental duplicates

-- ============================================================================
-- CONSTRAINT: Exactly one default wishlist per user/workspace
-- Current Issue: Nothing prevents INSERT of second default wishlist
-- Solution: Partial unique index (only indexes rows where is_default = 1)
-- Why partial: Normal UNIQUE index would only allow NULL or one row; 
--              we want unlimited non-default wishlists but only one default
-- ============================================================================
CREATE UNIQUE INDEX IF NOT EXISTS idx_wishlists_default_unique
  ON wishlists (1)  -- Constant 1: makes all matching rows compare the same
  WHERE is_default = 1;

-- ============================================================================
-- CONSTRAINT: Unique position within a formation
-- Current Issue: Nothing prevents duplicate position_order values in same formation
-- Impact: Formation display ambiguity if two elements have position_order = 2
-- Solution: Composite unique index on (formation_id, position_order)
-- Note: Reordering must handle duplicates during the operation (see repository pattern below)
-- ============================================================================
CREATE UNIQUE INDEX IF NOT EXISTS idx_formation_elements_position_unique
  ON formation_elements (formation_id, position_order);

-- ============================================================================
-- Supporting Indexes (Already created in migration 0011, keep reference)
-- ============================================================================
-- These were created in 0011 but are referenced here for completeness:
--   - idx_wishlists_name: Used for wishlist lookup by name
--   - idx_formation_elements_formation: Used for fetching all elements in formation

-- ============================================================================
-- Repository Pattern: Handling Formation Element Reordering
-- ============================================================================
-- When deleting a formation element, positions must be reordered to maintain
-- contiguous sequences (position 1, 2, 3... not 1, 3, 4...).
--
-- Implementation strategy (Rust side):
--
-- 1. Find the position of element to delete:
--    ```rust
--    let position = sqlx::query_scalar::<_, i32>(
--        "SELECT position_order FROM formation_elements WHERE id = ?"
--    )
--    .bind(&element_id)
--    .fetch_one(&self.db)
--    .await?;
--    ```
--
-- 2. Delete the element (FK constraint on formation_id is CASCADE, so this succeeds):
--    ```rust
--    sqlx::query("DELETE FROM formation_elements WHERE id = ?")
--        .bind(&element_id)
--        .execute(&self.db)
--        .await?;
--    ```
--
-- 3. Reorder elements after the deleted one (decrement position):
//    ```rust
//    sqlx::query(
//        "UPDATE formation_elements 
//         SET position_order = position_order - 1 
//         WHERE formation_id = ? AND position_order > ?"
//    )
//    .bind(&formation_id)
//    .bind(position)
//    .execute(&self.db)
//    .await?;
//    ```
//
// This ensures positions remain 1, 2, 3... after any deletion.
//
// If instead you want to allow sparse positions (1, 2, 4...) to avoid reordering,
// remove this unique index and handle duplicates differently. Current behavior
// assumes contiguous numbering for display/sorting purposes.

-- ============================================================================
-- Repository Pattern: Handling Default Wishlist Assignment
-- ============================================================================
-- Only one wishlist can be default. When setting a new default, clear the old one.
//
// Implementation strategy (Rust side):
//
// ```rust
// pub async fn set_default_wishlist(
//    &self, 
//    wishlist_id: &str
// ) -> Result<(), DomainError> {
//    // 1. Clear any existing defaults (atomic operation)
//    sqlx::query("UPDATE wishlists SET is_default = 0 WHERE is_default = 1")
//        .execute(&self.db)
//        .await
//        .map_err(|e| DomainError::database(e))?;
//    
//    // 2. Set new default (will fail if wishlist_id doesn't exist)
//    let rows = sqlx::query("UPDATE wishlists SET is_default = 1 WHERE id = ?")
//        .bind(wishlist_id)
//        .execute(&self.db)
//        .await
//        .map_err(|e| DomainError::database(e))?
//        .rows_affected();
//    
//    if rows == 0 {
//        return Err(DomainError::NotFound {
//            id: ErrorId::generate(),
//            resource: "Wishlist".to_string(),
//            identifier: wishlist_id.to_string(),
//        });
//    }
//    
//    Ok(())
// }
// ```
//
// Alternative: Use a transaction if atomicity across reads/updates is needed:
// ```rust
// let mut tx = self.db.begin().await?;
// sqlx::query("UPDATE wishlists SET is_default = 0 WHERE is_default = 1")
//    .execute(&mut *tx).await?;
// sqlx::query("UPDATE wishlists SET is_default = 1 WHERE id = ?")
//    .bind(wishlist_id)
//    .execute(&mut *tx).await?;
// tx.commit().await?;
// ```

-- ============================================================================
-- Summary of Unique Constraints Added
-- ============================================================================
-- 1. wishlists (1) WHERE is_default = 1: Ensures only one default wishlist
-- 2. formation_elements (formation_id, position_order): Ensures position uniqueness
//
// Impact:
//   - Wishlist queries: Guaranteed single default via unique index
//   - Formation rendering: Positions are unique within formation, allowing proper ordering
//   - Data integrity: Ambiguous formation or wishlist state is impossible
//
// Rust Side:
//   - Wishlist service must call set_default_wishlist() when changing default
//   - Formation service must reorder elements on deletion (see repository pattern above)
//   - Both patterns should be tested in src-tauri/tests/
//
// Testing Checklist:
//   - Try INSERT duplicate default wishlist; expect UNIQUE constraint violation
//   - Try INSERT duplicate (formation_id, position_order); expect UNIQUE constraint violation
//   - Create formation with elements 1, 2, 3; delete element 2; verify remaining are 1, 2 (not 1, 3)
//   - Set wishlist A as default; set wishlist B as default; verify A.is_default=0, B.is_default=1
//   - Run cargo test to verify all wishlist/formation tests pass
//   - Run pnpm specta:generate (no type changes)

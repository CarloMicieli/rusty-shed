# ADR 9: Localized Data Management and Full-Text Search Strategy

Status: Accepted

Date: 2026-01-24 (updated 2026-12-22: fallback for each field, English no longer required)

Deciders: Project Lead

## 1. Context and Problem Statement

The model railway collection management app requires a system to store and retrieve localized product descriptions (initially 4 languages: EN, DE, FR, IT). We need a solution that integrates with Tauri 2 (Rust/SQLite) and Svelte 5, supports _Full-Text Search_ (FTS), and maintains a Clean Architecture.

## 2. Decision Drivers

- **Scalability:** The ability to add new languages without schema migrations.
- **Search Performance:** High-speed searching of technical terms (e.g., "Dampflok", "Pantograph").
- **Type Safety:** Using Rust's type system to distinguish between plain strings and localized content.
- **IPC Efficiency:** Sending only the required language data to the Svelte 5 UI.

## 3. Considered Options

### **Option A: Relational Table (Translation Table)**

Separate table for strings with language codes.

- **Pros:**
  - Native SQLite FTS5 support for high-performance indexing.
  - Allows SQL-level filtering and fallback logic (COALESCE).
  - Keeps the main `products` table lean.
- **Cons:**
  - Requires `JOIN` operations for every read.
  - More boilerplate for `INSERT/UPDATE` operations.

### **Option B: JSON Blob**

- **Pros:**
  - Simplified schema; no extra tables or joins.
  - Faster reads for single rows.
- **Cons:**
  _ Poor FTS5 support (cannot easily index keys/values separately).
  _ Increases IPC payload if the entire blob is sent to the UI. \* Shifts filtering logic from the DB to the Rust application layer.
  Storing a JSON object `{"en": "...", "de": "..."}` in a column within the main products table.

## 4. Decision Outcome

Chosen Option: Option A (Relational Table)

### Justification

This approach is superior for a collection manager where search accuracy across different languages is a primary feature. We will use a "one-to-many" relationship coupled with SQLite FTS5 triggers to maintain data consistency and search performance.

### Consequences

Positive:

- **Data Integrity:** Foreign keys ensure that no translation exists without a parent product, preventing "orphan" text.
- **Search Performance:** By using a relational table and FTS5, searching for technical terms like "Dampflok" or "Epoche III" remains O(log N) even as the collection grows.
- **Minimal IPC Payload:** The app only sends the strings for the active language over the Tauri bridge, keeping memory usage low on the Svelte side.
- **Type Safety:** The `LocalizedString` type in Rust prevents developers from accidentally treating a localized object as a raw string.

Negative:

- **Increased Write Complexity:** Every "Create Product" action now requires multiple database inserts (one for the product, at least one for the translation).
- **Join Overhead:** Reading a product now requires a `LEFT JOIN`, which is slightly more CPU-intensive for the database than a simple single-table select.
- **Migration Management:** Adding a new localized field (e.g., adding a `short_history` field) now requires updating both the relational table and the FTS5 virtual table/triggers.

Neutral / Risks:

- **Fallback Maintenance:** No language is guaranteed to be present, English included. Every query that reads a text must apply the fallback rules below.
- **Trigger Maintenance:** If the database schema changes, triggers must be manually updated to keep the `product_search_idx` in sync, as SQLx cannot verify triggers at compile-time.

### Rules for reading and writing

- **Fallback for each field:** The description and the details are resolved separately: the active language, then English, then the first language with a text, by code. The two can therefore come from different languages, and each is returned with its own.
- **At least one description:** A model needs a description in one language, whichever it is.
- **A save never crosses languages:** Editing a text writes only the language being edited. A text shown as a fallback is never a draft for the active language, nor copied to it.
- **Blank is missing:** A blank text is removed, and the fallback applies again.
- **All languages at once:** `get_railway_model_translations` and `update_railway_model_texts` read and replace the texts in every language, as `LocalizedText`. Every other command only sends the resolved text.
- **Existing models:** Adding a model that is already there fills in the languages it lacks, and overwrites none.

## 5. More Information

### Technical Implementation Details

#### Database Schema & FTS

```sql
-- Core Railway Model Table
CREATE TABLE railway_models (
    id TEXT PRIMARY KEY,
    manufactuer_id TEXT NOT NULL,
    product_code TEXT NOT NULL,
    ....
);

-- Localization Table
CREATE TABLE railway_model_translations (
    railway_model_id TEXT NOT NULL,
    language_code TEXT NOT NULL,
    description TEXT,
    details TEXT,
    PRIMARY KEY (railway_model_id, language_code),
    FOREIGN KEY (railway_model_id) REFERENCES railway_models(id)
);

-- Search Index
CREATE VIRTUAL TABLE railway_model_search_idx USING fts5(
    railway_model_id UNINDEXED,
    language_code,
    description,
    details,
    tokenize = 'unicode61'
);

-- Trigger to keep search index in sync
CREATE TRIGGER tr_railway_model_translations_insert
AFTER INSERT ON railway_model_translations BEGIN
  INSERT INTO railway_model_search_idx(
    railway_model_id, language_code, description, details
  )
  VALUES (
    new.railway_model_id, new.language_code, new.description, new.details
  );
END;
```

#### Domain Layer: Custom Types

`LocalizedField` is a text resolved for the user, with the language it is really in. `LocalizedText` holds a text in every language, to create and edit it.

```rust
pub struct LocalizedField {
    pub lang: Language,
    pub value: String,
}

pub struct LocalizedText {
    pub en: Option<String>,
    pub it: Option<String>,
    pub de: Option<String>,
    pub fr: Option<String>,
}
```

#### Infrastructure Layer: Fetching with Fallback

Each field picks its own row, so a language that only has a description does not hide the details of another one.

```sql
SELECT m.id,
       d.description,
       d.language_code AS description_lang,
       x.details,
       x.language_code AS details_lang
FROM railway_models m
LEFT JOIN railway_model_translations d
  ON d.railway_model_id = m.id
 AND d.language_code = (
       SELECT language_code
       FROM railway_model_translations
       WHERE railway_model_id = m.id AND TRIM(COALESCE(description, '')) <> ''
       ORDER BY language_code = ?1 DESC, language_code <> 'en', language_code
       LIMIT 1)
LEFT JOIN railway_model_translations x
  ON x.railway_model_id = m.id
 AND x.language_code = (/* the same, for details */)
WHERE m.id = ?2;
```

#### UI Layer: Svelte 5 Integration

The model page shows a badge next to a text that is not in the active language. Editing starts empty in that case, with the other text below for reference.

```svelte
<h1>{model.description}</h1>
<LanguageFallbackBadge lang={model.descriptionLang} />
```

-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The list price printed on the publication, whoever has it. What the user paid is in
-- publication_purchases, and only that counts as spending.
ALTER TABLE publications
    ADD COLUMN cover_price_amount INTEGER CHECK (cover_price_amount > 0); -- Minor currency units
ALTER TABLE publications
    ADD COLUMN cover_price_currency TEXT
        CHECK (cover_price_currency IN ('EUR', 'USD', 'GBP', 'JPY', 'CHF'))
        CHECK ((cover_price_amount IS NULL) = (cover_price_currency IS NULL));

-- What a publication is about, in the languages of the application. They have nothing to do with
-- the language it is printed in.
CREATE TABLE publication_translations
(
    publication_id TEXT NOT NULL,
    language_code  TEXT NOT NULL,
    description    TEXT NOT NULL CHECK (trim(description) <> ''),
    created_at     TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at     TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (publication_id, language_code),
    FOREIGN KEY (publication_id) REFERENCES publications (id) ON DELETE CASCADE
);

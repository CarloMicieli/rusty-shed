-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The hardware that can be fitted to an owned rolling stock.

CREATE TABLE coupler_types
(
    id                TEXT PRIMARY KEY,
    manufacturer      TEXT NOT NULL,
    name              TEXT NOT NULL,
    compatible_socket TEXT NOT NULL
);

CREATE TABLE decoders
(
    id                TEXT PRIMARY KEY,
    manufacturer_id   TEXT    NOT NULL,
    product_code      TEXT,
    decoder_type      TEXT    NOT NULL,
    protocol          TEXT    NOT NULL,
    decoder_interface TEXT    NOT NULL,
    version           INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers (id) ON DELETE RESTRICT
);

CREATE INDEX idx_decoders_manufacturer_id ON decoders (manufacturer_id);

-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

INSERT INTO magazine_series (id, name)
VALUES ('trn:magazine-series:railway-modeller', 'Railway Modeller'),
       ('trn:magazine-series:tutto-treno', 'Tutto Treno'),
       ('trn:magazine-series:no-issues', 'No Issues');

INSERT INTO publications (id, type, language, pages)
VALUES ('trn:publication:freight-cars', 'BOOK', 'en', 320),
       ('trn:publication:le-locomotive', 'BOOK', 'it', NULL),
       ('trn:publication:railway-modeller-issue-125a', 'MAGAZINE', 'en', 98);

INSERT INTO books (publication_id, title, publisher, isbn, edition)
VALUES ('trn:publication:freight-cars', 'Freight Cars', 'Rail Press', '9780306406157', 'Second'),
       ('trn:publication:le-locomotive', 'Le locomotive', 'Edizioni Treni', NULL, NULL);

-- Not in the order of their positions
INSERT INTO book_authors (publication_id, position, name)
VALUES ('trn:publication:freight-cars', 1, 'Adam Brown'),
       ('trn:publication:freight-cars', 0, 'Zoe Smith'),
       ('trn:publication:le-locomotive', 0, 'Mario Rossi');

INSERT INTO magazine_issues (publication_id, series_id, number, period_kind, period_year, start_month, end_month)
VALUES ('trn:publication:railway-modeller-issue-125a', 'trn:magazine-series:railway-modeller', '125A',
        'MONTH_RANGE', 2024, 7, 8);

-- "Le locomotive" is neither owned nor wanted
INSERT INTO user_publications (publication_id, status, acquired_at, notes)
VALUES ('trn:publication:freight-cars', 'OWNED', '2025-01-10', 'Signed copy'),
       ('trn:publication:railway-modeller-issue-125a', 'WANTED', NULL, NULL);

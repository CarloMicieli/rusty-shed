-- noinspection SqlResolveForFile
-- noinspection SqlNoDataSourceInspectionForFile
-- noinspection SqlResolveInspectionForFile

-- The code that the manufacturer sells the product with. Not known for the products added before
-- this column, and not unique, as the name already tells the products of a manufacturer apart.
ALTER TABLE spare_products
    ADD COLUMN product_code TEXT;

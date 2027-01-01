-- The series of the FS E.633 are now in the built-in prototypes, so the class is a family.
-- The seeder never changes a prototype that is already there.
UPDATE prototypes
SET family_code = 'E.633'
WHERE id = 'trn:prototype:fs-e633'
  AND family_code IS NULL;

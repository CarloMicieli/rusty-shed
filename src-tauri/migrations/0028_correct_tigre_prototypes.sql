-- The seeder never changes a prototype that is already there, so these corrections to the
-- built-in ones need a migration. What the user has changed stays as it is.

-- The series of the FS E.633 are now in the built-in prototypes, so the class is a family.
UPDATE prototypes
SET family_code = 'E.633'
WHERE id = 'trn:prototype:fs-e633'
  AND family_code IS NULL;

-- The nickname of the FS E.652 is Tigrone: the Tigre are the E.632 and the E.633.
UPDATE prototype_translations
SET friendly_name = 'Tigrone'
WHERE prototype_id IN ('trn:prototype:fs-e652', 'trn:prototype:fs-e652-proto')
  AND friendly_name = 'Tigre';

/// Result of duplicate checking for a single entity type.
///
/// Used by import repository to report how many records are duplicates
/// (already in database) vs. new records to be imported.
#[derive(Debug, Clone, Default)]
pub struct DuplicateCheckResult {
    /// IDs from the manifest that already exist in the database
    pub duplicate_ids: Vec<String>,
    /// IDs from the manifest that are new (not in database)
    pub new_ids: Vec<String>,
}

impl DuplicateCheckResult {
    /// Count of duplicates found
    pub fn duplicate_count(&self) -> usize {
        self.duplicate_ids.len()
    }

    /// Count of new records
    pub fn new_count(&self) -> usize {
        self.new_ids.len()
    }

    /// Total count (duplicates + new)
    pub fn total_count(&self) -> usize {
        self.duplicate_ids.len() + self.new_ids.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_count_duplicates() {
        let result = DuplicateCheckResult {
            duplicate_ids: vec!["id1".to_string(), "id2".to_string()],
            new_ids: vec!["id3".to_string()],
        };
        assert_eq!(result.duplicate_count(), 2);
        assert_eq!(result.new_count(), 1);
        assert_eq!(result.total_count(), 3);
    }

    #[test]
    fn it_should_have_no_duplicates_by_default() {
        let result = DuplicateCheckResult::default();
        assert_eq!(result.duplicate_count(), 0);
        assert_eq!(result.new_count(), 0);
        assert_eq!(result.total_count(), 0);
    }
}

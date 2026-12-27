//! Names of wishlists, which are unique without counting their case and the spaces around them.

use std::collections::HashSet;

/// What two names have in common when they count as the same.
fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Tells whether two names count as the same.
pub fn is_same_name(one: &str, other: &str) -> bool {
    key(one) == key(other)
}

/// The names already in use, to give a free one to each new wishlist.
#[derive(Debug, Default)]
pub struct TakenNames(HashSet<String>);

impl TakenNames {
    /// Takes a name, or the first free number after it, such as `Christmas (2)`.
    ///
    /// # Returns
    /// The name that was taken, which is no longer free.
    pub fn take(&mut self, name: &str) -> String {
        if self.0.insert(key(name)) {
            return name.to_string();
        }
        let mut number = 2u32;
        loop {
            let numbered = format!("{} ({number})", name.trim());
            if self.0.insert(key(&numbered)) {
                return numbered;
            }
            number += 1;
        }
    }
}

impl<S: AsRef<str>> FromIterator<S> for TakenNames {
    fn from_iter<I: IntoIterator<Item = S>>(names: I) -> Self {
        Self(names.into_iter().map(|name| key(name.as_ref())).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_keep_a_free_name() {
        let mut names = TakenNames::from_iter(["Christmas"]);

        assert_eq!(names.take("Birthday"), "Birthday");
    }

    #[test]
    fn it_should_number_a_name_that_differs_only_in_case_and_spaces() {
        let mut names = TakenNames::from_iter(["Christmas"]);

        assert_eq!(names.take(" christmas "), "christmas (2)");
    }

    #[test]
    fn it_should_use_the_first_free_number() {
        let mut names = TakenNames::from_iter(["Christmas", "CHRISTMAS (2)", "Christmas (4)"]);

        assert_eq!(names.take("Christmas"), "Christmas (3)");
        assert_eq!(names.take("Christmas"), "Christmas (5)");
    }
}

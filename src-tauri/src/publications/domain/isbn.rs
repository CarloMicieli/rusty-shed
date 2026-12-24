use crate::core::domain::domain_error::DomainError;
use serde::{Deserialize, Serialize};
use std::fmt;

/// An ISBN, kept as the 13 digits without hyphens.
///
/// An ISBN-10 is turned into the ISBN-13 of the same book, so that the two
/// forms of one number are never taken for different books.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct Isbn(String);

impl Isbn {
    /// Reads an ISBN-10 or ISBN-13, with or without hyphens and spaces.
    pub fn parse(input: &str) -> Result<Self, DomainError> {
        let text: String = input
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .collect();
        let isbn = match text.len() {
            10 => from_isbn_10(&text),
            13 => from_isbn_13(&text),
            _ => None,
        };
        isbn.map(Self).ok_or_else(|| {
            DomainError::validation_general(format!("'{input}' is not a valid ISBN"))
        })
    }
}

impl AsRef<str> for Isbn {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Isbn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn digits(text: &str) -> Option<Vec<u32>> {
    // `to_digit` on ASCII only: the length was counted in bytes
    text.chars().map(|c| c.to_digit(10)).collect()
}

fn check_digit_13(first_twelve: &[u32]) -> u32 {
    let sum: u32 = first_twelve
        .iter()
        .enumerate()
        .map(|(index, digit)| if index % 2 == 0 { *digit } else { digit * 3 })
        .sum();
    (10 - sum % 10) % 10
}

fn from_isbn_13(text: &str) -> Option<String> {
    let digits = digits(text)?;
    let (last, first) = digits.split_last()?;
    let is_book = text.starts_with("978") || text.starts_with("979");
    (is_book && check_digit_13(first) == *last).then(|| text.to_string())
}

fn from_isbn_10(text: &str) -> Option<String> {
    let (first, last) = text.split_at_checked(9)?;
    let check = match last {
        "X" | "x" => 10,
        _ => last.parse::<u32>().ok()?,
    };
    let sum: u32 = digits(first)?
        .iter()
        .zip((2..=10).rev())
        .map(|(digit, weight)| digit * weight)
        .sum();
    if !(sum + check).is_multiple_of(11) {
        return None;
    }
    let body = format!("978{first}");
    let check = check_digit_13(&digits(&body)?);
    Some(format!("{body}{check}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::isbn_13("978-0-306-40615-7", "9780306406157")]
    #[case::isbn_13_plain("9780306406157", "9780306406157")]
    #[case::isbn_10("0-306-40615-2", "9780306406157")]
    #[case::isbn_10_x("0 8044 2957 X", "9780804429573")]
    #[case::isbn_10_lower_x("080442957x", "9780804429573")]
    fn it_should_accept_valid_numbers(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(Isbn::parse(input).unwrap().as_ref(), expected);
    }

    #[rstest]
    #[case::empty("")]
    #[case::wrong_check_digit_13("9780306406158")]
    #[case::wrong_check_digit_10("0306406153")]
    #[case::not_a_book("4006381333931")]
    #[case::too_short("978030640615")]
    #[case::letters("97803064O6157")]
    #[case::x_in_the_middle("03064X6152")]
    #[case::not_ascii("èèèèè")]
    #[case::not_ascii_across_the_split("12345678è")]
    fn it_should_reject_anything_else(#[case] input: &str) {
        assert!(Isbn::parse(input).is_err());
    }
}

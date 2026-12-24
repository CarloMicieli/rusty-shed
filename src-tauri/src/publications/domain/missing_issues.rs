use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Consecutive numbers without an issue; both ends are included.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MissingIssues {
    pub from: u32,
    pub to: u32,
    /// Only for magazines that number their issues from 1 again every year.
    pub year: Option<i32>,
}

/// Finds the gaps between the lowest and the highest number of a magazine.
///
/// It takes the number and the year of every issue. Numbers that are not whole,
/// such as those of special issues, are left out. A number used in more than one
/// year means that every year has its own numbering.
pub fn find_missing_issues<'a>(
    issues: impl IntoIterator<Item = (&'a str, i32)>,
) -> Vec<MissingIssues> {
    let mut years_by_number: BTreeMap<u32, BTreeSet<i32>> = BTreeMap::new();
    for (number, year) in issues {
        if let Some(number) = whole_number(number) {
            years_by_number.entry(number).or_default().insert(year);
        }
    }

    if years_by_number.values().all(|years| years.len() == 1) {
        return gaps(years_by_number.into_keys(), None);
    }

    let mut numbers_by_year: BTreeMap<i32, Vec<u32>> = BTreeMap::new();
    for (number, years) in years_by_number {
        for year in years {
            numbers_by_year.entry(year).or_default().push(number);
        }
    }
    numbers_by_year
        .into_iter()
        .flat_map(|(year, numbers)| gaps(numbers, Some(year)))
        .collect()
}

fn whole_number(text: &str) -> Option<u32> {
    // `parse` alone would take "+5"
    text.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| text.parse().ok())
        .flatten()
}

fn gaps(sorted: impl IntoIterator<Item = u32>, year: Option<i32>) -> Vec<MissingIssues> {
    let mut missing = Vec::new();
    let mut previous: Option<u32> = None;
    for number in sorted {
        if let Some(previous) = previous
            && number - previous > 1
        {
            missing.push(MissingIssues {
                from: previous + 1,
                to: number - 1,
                year,
            });
        }
        previous = Some(number);
    }
    missing
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::none(&[], &[])]
    #[case::complete(&[("1", 2024), ("2", 2024), ("3", 2025)], &[])]
    #[case::one(&[("102", 2025), ("100", 2025)], &[(101, 101, None)])]
    #[case::ranges(&[("1", 2024), ("5", 2024), ("7", 2025)], &[(2, 4, None), (6, 6, None)])]
    #[case::special_issues(&[("1", 2025), ("Special 3", 2025), ("+9", 2025)], &[])]
    #[case::leading_zeros(&[("01", 2025), ("3", 2025)], &[(2, 2, None)])]
    #[case::largest(&[("4294967294", 1999), ("4294967295", 1999)], &[])]
    #[case::numbered_by_year(
        &[("1", 2024), ("3", 2024), ("1", 2025), ("2", 2025), ("4", 2025)],
        &[(2, 2, Some(2024)), (3, 3, Some(2025))]
    )]
    fn it_should_find_the_gaps(
        #[case] issues: &[(&str, i32)],
        #[case] expected: &[(u32, u32, Option<i32>)],
    ) {
        let found: Vec<_> = find_missing_issues(issues.iter().copied())
            .into_iter()
            .map(|gap| (gap.from, gap.to, gap.year))
            .collect();
        assert_eq!(found, expected);
    }
}

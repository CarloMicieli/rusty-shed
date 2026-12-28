use serde::{Deserialize, Serialize};

/// From this number of purchases on, a seller is a frequent one.
const FREQUENT_PURCHASES: i64 = 25;

/// A seller with one purchase out of this many is a frequent one too: a share of 25%.
const FREQUENT_SHARE: i64 = 4;

/// Below this number of purchases, of any seller, their shares don't mean anything yet.
const MIN_PURCHASES_FOR_SHARE: i64 = 10;

/// Whether a seller is one of the favourites of the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum FavouriteStatus {
    /// Not a favourite, but it becomes one when the user buys from it often.
    #[default]
    Undecided,
    /// Added by the user, or because of the purchases.
    Favourite,
    /// Removed by the user: only the user can add it again.
    Removed,
}

impl FavouriteStatus {
    /// The status as it is stored: nothing when it is undecided.
    pub fn from_flag(flag: Option<bool>) -> Self {
        match flag {
            None => Self::Undecided,
            Some(true) => Self::Favourite,
            Some(false) => Self::Removed,
        }
    }

    /// The opposite of [`from_flag`](Self::from_flag).
    pub fn to_flag(self) -> Option<bool> {
        match self {
            Self::Undecided => None,
            Self::Favourite => Some(true),
            Self::Removed => Some(false),
        }
    }

    pub fn is_favourite(self) -> bool {
        self == Self::Favourite
    }
}

/// How many purchases were recorded, of every kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SellerPurchaseCounts {
    /// Those from the seller.
    pub from_seller: i64,
    /// All of them, also those without a seller.
    pub total: i64,
}

impl SellerPurchaseCounts {
    /// Whether the user buys from the seller often enough to make it a favourite.
    pub fn is_frequent(self) -> bool {
        self.from_seller >= FREQUENT_PURCHASES
            || (self.total >= MIN_PURCHASES_FOR_SHARE
                && self.from_seller * FREQUENT_SHARE >= self.total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::all_of_too_few(9, 9, false)]
    #[case::enough_purchases_and_share(3, 10, true)]
    #[case::small_share(2, 10, false)]
    #[case::exactly_a_quarter(3, 12, true)]
    #[case::just_under_a_quarter(3, 13, false)]
    #[case::one_too_few_with_a_small_share(24, 1000, false)]
    #[case::enough_with_a_small_share(25, 1000, true)]
    #[case::nothing(0, 0, false)]
    fn it_should_tell_whether_a_seller_is_frequent(
        #[case] from_seller: i64,
        #[case] total: i64,
        #[case] expected: bool,
    ) {
        let counts = SellerPurchaseCounts { from_seller, total };

        assert_eq!(counts.is_frequent(), expected);
    }
}

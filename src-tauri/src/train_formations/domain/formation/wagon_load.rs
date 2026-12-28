//! The containers on a wagon of a train.

use crate::catalog::domain::railway_model::LengthOverBuffers;
use crate::catalog::domain::scale::Scale;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::length::Length;
use crate::core::domain::measure_units::MeasureUnit;
use rust_decimal::{Decimal, RoundingStrategy, prelude::ToPrimitive};
use serde::{Deserialize, Serialize};

/// The standard lengths of a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[sqlx(type_name = "TEXT", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContainerSize {
    Feet20,
    Feet30,
    Feet40,
    Feet45,
}

impl ContainerSize {
    /// The length of the real container, in millimetres. The first three are those of ISO 668,
    /// where a container is a little shorter than its name, so that two of 20 feet fit where one
    /// of 40 does.
    fn millimeters(self) -> Decimal {
        Decimal::from(match self {
            Self::Feet20 => 6058,
            Self::Feet30 => 9125,
            Self::Feet40 => 12192,
            Self::Feet45 => 13716,
        })
    }
}

/// Containers of the same kind on a wagon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow, specta::Type)]
pub struct WagonLoad {
    pub size: ContainerSize,
    /// Free text, such as the name of the shipping company.
    pub livery: Option<String>,
    pub quantity: i32,
}

impl WagonLoad {
    pub const MAX_QUANTITY: i32 = 99;

    /// The same load, with a livery only if it has a text.
    ///
    /// # Errors
    /// Returns [`DomainError::Validation`] when the quantity is out of range.
    pub fn checked(self) -> Result<Self, DomainError> {
        if !(1..=Self::MAX_QUANTITY).contains(&self.quantity) {
            return Err(DomainError::validation("The quantity is out of range"));
        }
        Ok(Self {
            livery: self
                .livery
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty()),
            ..self
        })
    }
}

/// How long the loads are, and the wagon that is too short for them, at the scale of the model.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, specta::Type)]
pub struct LoadsTooLong {
    pub loads_mm: f64,
    pub wagon_mm: f64,
}

impl LoadsTooLong {
    /// Compares the loads, at the scale of the model, with the length of the model.
    ///
    /// That length is over the buffers, so the wagon has less room than it tells. Loads that are
    /// longer surely don't fit; others can be too long too.
    ///
    /// Returns `None` when the loads are not longer, or nobody knows how long the wagon is.
    pub fn check(
        loads: &[WagonLoad],
        scale: &Scale,
        length: Option<&LengthOverBuffers>,
    ) -> Option<Self> {
        let length = length?;
        let wagon = match (length.millimeters, length.inches) {
            (Some(Length::Millimeters(value)), _) => value,
            (_, Some(Length::Inches(value))) => MeasureUnit::Inches
                .to(MeasureUnit::Millimeters)
                .convert(value),
            _ => return None,
        };
        let real: Decimal = loads
            .iter()
            .map(|load| load.size.millimeters() * Decimal::from(load.quantity))
            .sum();
        let loads = real / *scale.ratio();
        if loads <= wagon {
            return None;
        }
        let rounded = |value: Decimal| {
            value
                .round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero)
                .to_f64()
        };
        Some(Self {
            loads_mm: rounded(loads)?,
            wagon_mm: rounded(wagon)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rust_decimal_macros::dec;

    fn load(size: ContainerSize, quantity: i32) -> WagonLoad {
        WagonLoad {
            size,
            livery: None,
            quantity,
        }
    }

    fn check(loads: &[WagonLoad], scale: Scale, length: Decimal) -> Option<LoadsTooLong> {
        let length = LengthOverBuffers::from_millimeters(Length::Millimeters(length));
        LoadsTooLong::check(loads, &scale, Some(&length))
    }

    #[test]
    fn it_should_compare_all_the_loads_with_the_wagon_at_its_scale() {
        use ContainerSize::{Feet20, Feet30, Feet40, Feet45};
        // A wagon for 60 feet, 19.9 m long
        let wagon = dec!(228.7);
        assert_eq!(check(&[load(Feet20, 3)], Scale::H0, wagon), None);
        assert_eq!(
            check(&[load(Feet40, 1), load(Feet20, 1)], Scale::H0, wagon),
            None
        );
        assert_eq!(
            check(&[load(Feet45, 1), load(Feet20, 2)], Scale::H0, wagon),
            Some(LoadsTooLong {
                loads_mm: 296.9,
                wagon_mm: 228.7
            })
        );
        assert_eq!(
            check(&[load(Feet45, 2)], Scale::N, dec!(124.4)),
            Some(LoadsTooLong {
                loads_mm: 171.5,
                wagon_mm: 124.4
            })
        );
        assert!(check(&[load(Feet30, 3)], Scale::H0, wagon).is_some());
        assert_eq!(check(&[], Scale::H0, wagon), None);
    }

    #[test]
    fn it_should_read_a_length_in_inches() {
        let length = LengthOverBuffers::from_inches(Length::Inches(dec!(5)));
        let too_long =
            LoadsTooLong::check(&[load(ContainerSize::Feet45, 1)], &Scale::H0, Some(&length));
        assert_eq!(
            too_long,
            Some(LoadsTooLong {
                loads_mm: 157.7,
                wagon_mm: 127.0
            })
        );
    }

    #[test]
    fn it_should_not_compare_with_an_unknown_length() {
        let loads = [load(ContainerSize::Feet45, 9)];
        assert_eq!(LoadsTooLong::check(&loads, &Scale::H0, None), None);
        let empty = LengthOverBuffers::default();
        assert_eq!(LoadsTooLong::check(&loads, &Scale::H0, Some(&empty)), None);
    }

    #[test]
    fn it_should_refuse_a_quantity_out_of_range() {
        for quantity in [-1, 0, 100] {
            assert!(load(ContainerSize::Feet20, quantity).checked().is_err());
        }
        let blank = WagonLoad {
            livery: Some("  ".into()),
            ..load(ContainerSize::Feet20, 99)
        };
        assert_eq!(blank.checked().expect("load").livery, None);
    }
}

use crate::core::domain::domain_error::DomainError;
use crate::core::domain::validation::ValidationError;
use isocountry::CountryCode;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;

/// It represents a physical street address.
///
/// Every part is optional, because often only some of them are known, for example the country.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct Address {
    /// the street address
    pub street_address: Option<String>,
    /// the (optional) extended information for the address
    pub extended_address: Option<String>,
    /// the city/town
    pub city: Option<String>,
    /// the region code; for example, the state or province.
    pub region: Option<String>,
    /// the postal code (ZIP code)
    pub postal_code: Option<String>,
    /// the ISO country code (ISO 3166-1 alpha-2)
    #[specta(type = Option<String>)]
    pub country: Option<CountryCode>,
}

impl Address {
    /// the street address
    pub fn street_address(&self) -> Option<&str> {
        self.street_address.as_deref()
    }

    /// the (optional) extended information for the address
    pub fn extended_address(&self) -> Option<&str> {
        self.extended_address.as_deref()
    }

    /// the city/town
    pub fn city(&self) -> Option<&str> {
        self.city.as_deref()
    }

    /// the region code; for example, the state or province.
    pub fn region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    /// the postal code (ZIP code)
    pub fn postal_code(&self) -> Option<&str> {
        self.postal_code.as_deref()
    }

    /// the ISO country code
    pub fn country_code(&self) -> Option<CountryCode> {
        self.country
    }

    /// Creates a new address builder
    pub fn builder() -> AddressBuilder {
        AddressBuilder::default()
    }
}

/// Builder for `Address`.
///
/// Construct a complete `Address` using the fluent-style builder API. Required fields are:
/// - street address
/// - city
/// - postal code
/// - country
///
/// Call `build()` to validate and obtain the final `Address` or an error indicating
/// which required field is missing.
#[derive(Default)]
pub struct AddressBuilder {
    street_address: Option<String>,
    extended_address: Option<String>,
    city: Option<String>,
    region: Option<String>,
    postal_code: Option<String>,
    country_code: Option<CountryCode>,
}

impl AddressBuilder {
    /// Set the street address.
    ///
    /// Example: `"22 Acacia Avenue"`.
    pub fn street_address(mut self, street_address: &str) -> AddressBuilder {
        self.street_address = Some(street_address.to_owned());
        self
    }

    /// Set the optional extended address information.
    ///
    /// Example: `"Apt. 999"`.
    pub fn extended_address(mut self, extended_address: &str) -> AddressBuilder {
        self.extended_address = Some(extended_address.to_owned());
        self
    }

    /// Set the city / town for the address.
    pub fn city(mut self, city: &str) -> AddressBuilder {
        self.city = Some(city.to_owned());
        self
    }

    /// Set the region (state/province) for the address.
    pub fn region(mut self, region: &str) -> AddressBuilder {
        self.region = Some(region.to_owned());
        self
    }

    /// Set the postal code (ZIP code) for the address.
    pub fn postal_code(mut self, postal_code: &str) -> AddressBuilder {
        self.postal_code = Some(postal_code.to_owned());
        self
    }

    /// Set the country using a `CountryCode` value (ISO 3166-1 alpha-3).
    ///
    /// Example: `CountryCode::GBR`.
    pub fn country(mut self, country_code: CountryCode) -> AddressBuilder {
        self.country_code = Some(country_code);
        self
    }

    /// Set the country using an ISO 3166-1 alpha-2 code string.
    ///
    /// Accepts a two-letter country code (for example, `"GB"`, `"IT"`). If the provided
    /// string cannot be parsed into a known country the builder's country remains `None`.
    /// This method does not return an error; validation occurs when `build()` is called.
    pub fn country_code(mut self, country_code: &str) -> AddressBuilder {
        self.country_code = CountryCode::for_alpha2(country_code).ok();
        self
    }

    /// Validate and build the `Address`.
    ///
    /// Returns `Ok(Address)` when all required fields are present. If a required field is
    /// missing, returns an `AddressBuilderError` indicating which field is missing.
    pub fn build(self) -> Result<Address, AddressBuilderError> {
        let street_address = self
            .street_address
            .ok_or(AddressBuilderError::MissingStreetAddress)?;
        let extended_address = self.extended_address;
        let city = self.city.ok_or(AddressBuilderError::MissingCity)?;
        let region = self.region;
        let postal_code = self
            .postal_code
            .ok_or(AddressBuilderError::MissingPostalCode)?;
        let country_code = self
            .country_code
            .ok_or(AddressBuilderError::MissingCountry)?;

        Ok(Address {
            street_address: Some(street_address),
            extended_address,
            city: Some(city),
            region,
            postal_code: Some(postal_code),
            country: Some(country_code),
        })
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq, Copy, Clone)]
/// Errors returned when `AddressBuilder::build()` is called and a required field is missing.
pub enum AddressBuilderError {
    /// The street address was not provided.
    #[error("street address is required")]
    MissingStreetAddress,

    /// The city was not provided.
    #[error("city is required")]
    MissingCity,

    /// The postal code was not provided.
    #[error("postal code is required")]
    MissingPostalCode,

    /// The country was not provided.
    #[error("country is required")]
    MissingCountry,
}

/// The raw parts of an address, as sent by a form or stored in the database.
#[derive(Debug, Clone, Default)]
pub struct AddressFields {
    pub street: Option<String>,
    pub extended: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal: Option<String>,
    pub country: Option<String>,
}

/// The country is not an ISO 3166-1 alpha-2 code.
#[derive(Debug, thiserror::Error, PartialEq, Eq, Clone)]
#[error("unknown country code: {0}")]
pub struct UnknownCountryCode(pub String);

impl From<UnknownCountryCode> for DomainError {
    fn from(error: UnknownCountryCode) -> Self {
        DomainError::validation_fields(HashMap::from([(
            "countryCode".to_string(),
            vec![ValidationError {
                code: Cow::Borrowed("unknown_country"),
                message: Some(Cow::Owned(error.to_string())),
                params: HashMap::new(),
            }],
        )]))
    }
}

/// Reads an ISO 3166-1 alpha-2 country code, in upper or lower case.
///
/// # Errors
/// `UnknownCountryCode` when no country has that code.
pub fn parse_country_code(code: &str) -> Result<CountryCode, UnknownCountryCode> {
    CountryCode::for_alpha2_caseless(code.trim()).map_err(|_| UnknownCountryCode(code.to_string()))
}

impl AddressFields {
    /// Builds the address from the parts that have a value, or `None` when all are blank.
    ///
    /// # Errors
    /// `UnknownCountryCode` when the country is not an ISO 3166-1 alpha-2 code.
    pub fn into_address(self) -> Result<Option<Address>, UnknownCountryCode> {
        let country = filled(self.country)
            .map(|code| parse_country_code(&code))
            .transpose()?;

        let address = Address {
            street_address: filled(self.street),
            extended_address: filled(self.extended),
            city: filled(self.city),
            region: filled(self.region),
            postal_code: filled(self.postal),
            country,
        };

        Ok((address != Address::default()).then_some(address))
    }
}

fn filled(value: Option<String>) -> Option<String> {
    value.filter(|text| !text.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    mod addresses {
        use super::*;
        use pretty_assertions::assert_eq;
        use rstest::rstest;

        #[test]
        fn it_should_create_new_addresses() {
            let address = Address::builder()
                .street_address("22 acacia avenue")
                .extended_address("Apt. 999")
                .region("Essex")
                .city("London")
                .country(CountryCode::GBR)
                .postal_code("123456")
                .build()
                .unwrap();

            assert_eq!(Some("22 acacia avenue"), address.street_address());
            assert_eq!(Some("Apt. 999"), address.extended_address());
            assert_eq!(Some("Essex"), address.region());
            assert_eq!(Some("London"), address.city());
            assert_eq!(Some(CountryCode::GBR), address.country_code());
            assert_eq!(Some("123456"), address.postal_code());
        }

        #[rstest]
        #[case(
            None,
            Some("postal_code"),
            Some("city"),
            Some(CountryCode::ITA),
            Err(AddressBuilderError::MissingStreetAddress)
        )]
        #[case(
            Some("street_address"),
            None,
            Some("city"),
            Some(CountryCode::ITA),
            Err(AddressBuilderError::MissingPostalCode)
        )]
        #[case(
            Some("street_address"),
            Some("postal_code"),
            None,
            Some(CountryCode::ITA),
            Err(AddressBuilderError::MissingCity)
        )]
        #[case(
            Some("street_address"),
            Some("postal_code"),
            Some("city"),
            None,
            Err(AddressBuilderError::MissingCountry)
        )]
        fn it_should_validate_the_required_value(
            #[case] street_address: Option<&str>,
            #[case] postal_code: Option<&str>,
            #[case] city: Option<&str>,
            #[case] country: Option<CountryCode>,
            #[case] expected: Result<Address, AddressBuilderError>,
        ) {
            let mut address_builder = Address::builder();

            if let Some(street_address) = street_address {
                address_builder = address_builder.street_address(street_address);
            }
            if let Some(postal_code) = postal_code {
                address_builder = address_builder.postal_code(postal_code);
            }
            if let Some(city) = city {
                address_builder = address_builder.city(city);
            }
            if let Some(country) = country {
                address_builder = address_builder.country(country);
            }

            let result = address_builder.build();
            assert_eq!(expected, result);
        }

        #[rstest]
        #[case("IT")]
        #[case(" it ")]
        fn it_should_accept_a_country_alone(#[case] country: &str) {
            let fields = AddressFields {
                street: Some("  ".to_string()),
                country: Some(country.to_string()),
                ..AddressFields::default()
            };

            assert_eq!(
                fields.into_address(),
                Ok(Some(Address {
                    country: Some(CountryCode::ITA),
                    ..Address::default()
                }))
            );
        }

        #[test]
        fn it_should_refuse_an_unknown_country() {
            let fields = AddressFields {
                country: Some("ZZ".to_string()),
                ..AddressFields::default()
            };

            assert_eq!(
                fields.into_address(),
                Err(UnknownCountryCode("ZZ".to_string()))
            );
        }

        #[test]
        fn it_should_have_no_address_when_all_the_parts_are_blank() {
            let fields = AddressFields {
                city: Some(String::new()),
                country: Some(String::new()),
                ..AddressFields::default()
            };

            assert_eq!(fields.into_address(), Ok(None));
        }
    }
}

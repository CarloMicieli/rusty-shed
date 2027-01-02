//! The CSV files of the folder `seed`: the records that come with the application.

use crate::core::infrastructure::logos::{self, LogoOwner, SeedLogo};
use anyhow::Context;
use std::borrow::Cow;
use std::fmt;
use std::path::Path;

macro_rules! embedded {
    ($name:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/seed/", $name))
    };
}

/// One of the files of the seed.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum SeedFile {
    RailwayCompanies,
    Manufacturers,
    Decoders,
    TrackProducts,
    Sellers,
    TrainCategories,
    Prototypes,
    PrototypeTranslations,
    Liveries,
    Couplers,
}

impl SeedFile {
    /// Every file, in the order of the import: a file comes after the ones that it refers to.
    pub const ALL: [Self; 10] = [
        Self::RailwayCompanies,
        Self::Manufacturers,
        Self::Decoders,
        Self::TrackProducts,
        Self::Sellers,
        Self::TrainCategories,
        Self::Prototypes,
        Self::PrototypeTranslations,
        Self::Liveries,
        Self::Couplers,
    ];

    /// The name of the file in the folder.
    pub fn name(self) -> &'static str {
        match self {
            Self::RailwayCompanies => "railway_companies.csv",
            Self::Manufacturers => "manufacturers.csv",
            Self::Decoders => "decoders.csv",
            Self::TrackProducts => "track_products.csv",
            Self::Sellers => "sellers.csv",
            Self::TrainCategories => "train_categories.csv",
            Self::Prototypes => "prototypes.csv",
            Self::PrototypeTranslations => "prototype_translations.csv",
            Self::Liveries => "liveries.csv",
            Self::Couplers => "couplers.csv",
        }
    }

    /// The header of the file, which has the columns in the order that the seeder reads.
    ///
    /// This is the only place to change when a file gets a new column.
    #[rustfmt::skip]
    pub fn columns(self) -> &'static [&'static str] {
        match self {
            Self::RailwayCompanies => &[
                "id", "name", "registered_company_name", "country_code", "status",
                "operating_since", "operating_until",
            ],
            Self::Manufacturers => &[
                "id", "name", "registered_company_name", "status", "country_code", "website_url",
            ],
            Self::Decoders => &[
                "id", "manufacturer_id", "product_code", "decoder_type", "protocol",
                "decoder_interface",
            ],
            Self::TrackProducts => &[
                "id", "track_id", "manufacturer_id", "product_code", "with_roadbed", "length_mm",
                "radius_mm", "track_code", "track_type", "scale", "power_method", "description",
            ],
            Self::Sellers => &[
                "id", "name", "type", "email", "phone", "website_url", "street_address", "city",
                "region", "postal_code", "country_code",
            ],
            Self::TrainCategories => &["id", "name"],
            Self::Prototypes => &[
                "id", "railway_company_id", "series_code", "variant_code", "specification_type",
                "type", "service_level", "elements_count", "is_permanently_coupled",
                "is_motorized", "default_is_dummy", "family_code",
            ],
            Self::PrototypeTranslations => &[
                "prototype_id",
                "series_label_it", "series_label_en", "series_label_de", "series_label_fr",
                "friendly_name_it", "friendly_name_en", "friendly_name_de", "friendly_name_fr",
                "notes_it", "notes_en", "notes_de", "notes_fr",
            ],
            Self::Liveries => &["id", "railway_company_id", "code", "it", "en", "de", "fr"],
            Self::Couplers => &["id", "manufacturer_id", "name", "compatible_socket"],
        }
    }

    fn embedded(self) -> &'static str {
        match self {
            Self::RailwayCompanies => embedded!("railway_companies.csv"),
            Self::Manufacturers => embedded!("manufacturers.csv"),
            Self::Decoders => embedded!("decoders.csv"),
            Self::TrackProducts => embedded!("track_products.csv"),
            Self::Sellers => embedded!("sellers.csv"),
            Self::TrainCategories => embedded!("train_categories.csv"),
            Self::Prototypes => embedded!("prototypes.csv"),
            Self::PrototypeTranslations => embedded!("prototype_translations.csv"),
            Self::Liveries => embedded!("liveries.csv"),
            Self::Couplers => embedded!("couplers.csv"),
        }
    }
}

impl fmt::Display for SeedFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The text of every file of the seed.
#[derive(Clone)]
pub struct SeedFiles {
    contents: [Cow<'static, str>; SeedFile::ALL.len()],
    logos: Vec<SeedLogo>,
}

impl SeedFiles {
    /// The files that are compiled into the application.
    pub fn embedded() -> Self {
        Self {
            contents: SeedFile::ALL.map(|file| Cow::Borrowed(file.embedded())),
            logos: logos::embedded(),
        }
    }

    /// The files of a folder. One that isn't there is the one of the application.
    pub fn read_from(folder: &Path) -> anyhow::Result<Self> {
        anyhow::ensure!(folder.is_dir(), "Not a folder: {}", folder.display());
        let mut files = Self::embedded();
        let mut found = false;
        for file in SeedFile::ALL {
            let path = folder.join(file.name());
            if path.exists() {
                let content = std::fs::read_to_string(&path)
                    .with_context(|| format!("Failed to read {}", path.display()))?;
                files.contents[file as usize] = Cow::Owned(content);
                found = true;
            }
        }
        anyhow::ensure!(found, "No seed file in {}", folder.display());
        Ok(files)
    }

    pub fn content(&self, file: SeedFile) -> &str {
        &self.contents[file as usize]
    }

    /// The logos, which are always the ones of the application.
    pub fn logos(&self, owner: LogoOwner) -> impl Iterator<Item = &SeedLogo> {
        self.logos.iter().filter(move |logo| logo.owner == owner)
    }

    /// Adds a logo, or replaces it.
    #[cfg(test)]
    pub fn with_logo(mut self, owner: LogoOwner, name: &str, symbol: &str) -> Self {
        self.logos
            .retain(|logo| (logo.owner, logo.name.as_ref()) != (owner, name));
        self.logos.push(SeedLogo {
            owner,
            name: name.to_string().into(),
            symbol: symbol.to_string().into(),
        });
        self
    }

    /// Files that have a header and no record.
    #[cfg(test)]
    pub fn empty() -> Self {
        Self {
            contents: SeedFile::ALL
                .map(|file| Cow::Owned(format!("{}\n", file.columns().join(",")))),
            logos: Vec::new(),
        }
    }

    /// Valid files with a few records that don't exist, for the tests of the seeder.
    #[cfg(test)]
    pub fn made_up() -> Self {
        Self::empty()
            .with(
                SeedFile::RailwayCompanies,
                &["trn:railway-company:alfa,Alfa,\"Alfa, Beta and Company\",IT,ACTIVE,1905-07-01,"],
            )
            .with(
                SeedFile::Manufacturers,
                &[
                    "trn:manufacturer:first,First,First Ltd,ACTIVE,IT,https://example.com",
                    "trn:manufacturer:second,Second,,ACTIVE,,",
                    "trn:manufacturer:third,Third,,ACTIVE,,",
                ],
            )
            .with(
                SeedFile::Decoders,
                &[
                    "trn:decoder:third:1,third,1,Sound,Dcc,NEM_652",
                    "trn:decoder:third:2,third,2,Plain,Mfx,PLUX_22",
                ],
            )
            .with(
                SeedFile::TrackProducts,
                &[
                    "trn:track:first:1,1,first,1,1,171.5,,83,straight,TT,DC,Straight",
                    "trn:track:first:2,2,first,2,0,,360,100,curved,H0,AC,Curve",
                    "trn:track:third:1,1,third,1,0,230,,,,,,Piece",
                ],
            )
            .with(
                SeedFile::Sellers,
                &[
                    "trn:seller:first,First Shop,SHOP,,555 1,,,,,,IT",
                    "trn:seller:second,Second Shop,PRIVATE,,,,,,,,",
                ],
            )
            .with(
                SeedFile::TrainCategories,
                &["trn:formation-category:night,Night"],
            )
            .with(
                SeedFile::Prototypes,
                &[
                    "trn:prototype:alfa-1,trn:railway-company:alfa,Alfa 1,b,LOCOMOTIVE,ELECTRIC_LOCOMOTIVE,,,,1,0,Alfa",
                    "trn:prototype:alfa-2,trn:railway-company:alfa,Alfa 2,,PASSENGER_CAR,,FIRST_SECOND,2,1,0,0,",
                ],
            )
            .with(
                SeedFile::PrototypeTranslations,
                &["trn:prototype:alfa-1,Prima serie,First series,1. Bauserie,Première série,,,,,,,,"],
            )
            .with(
                SeedFile::Liveries,
                &["trn:livery:alfa-red,trn:railway-company:alfa,red,Rosso,Red,Rot,Rouge"],
            )
            .with(
                SeedFile::Couplers,
                &["trn:coupler:third:1,trn:manufacturer:third,Third 1,NEM_362"],
            )
    }

    /// Adds records at the end of a file.
    #[cfg(test)]
    pub fn with(mut self, file: SeedFile, records: &[&str]) -> Self {
        for record in records {
            let content = self.contents[file as usize].to_mut();
            content.push_str(record);
            content.push('\n');
        }
        self
    }

    /// Changes a text of a file.
    #[cfg(test)]
    pub fn replacing(mut self, file: SeedFile, from: &str, to: &str) -> Self {
        let content = self.content(file).replace(from, to);
        self.contents[file as usize] = Cow::Owned(content);
        self
    }
}

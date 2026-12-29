//! The logos of the seed: one SVG `<symbol>` in each file of the folders `manufacturer_logos` and
//! `railway_company_logos`.

use crate::catalog::domain::railway_model::BaseEpoch;
use std::borrow::Cow;

/// Whose logo it is.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LogoOwner {
    Manufacturer,
    RailwayCompany,
}

/// A logo of the seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedLogo {
    pub owner: LogoOwner,
    /// The name of the file. It is the last part of the id of the owner, which the epochs may follow
    /// for a railway company: `fs` is the fallback, `fs_vi` and `fs_iv-v` are for some epochs.
    pub name: Cow<'static, str>,
    pub symbol: Cow<'static, str>,
}

/// The first and the last epoch of a logo, from 1 to 6.
pub type EpochRange = (u8, u8);

/// What a symbol can be made of. The application puts it into its pages as it is.
const ELEMENTS: [&str; 9] = [
    "symbol", "g", "path", "circle", "ellipse", "rect", "polygon", "polyline", "line",
];

impl SeedLogo {
    pub fn owner_id(&self) -> String {
        match self.owner {
            LogoOwner::Manufacturer => format!("trn:manufacturer:{}", self.name),
            LogoOwner::RailwayCompany => {
                let (slug, _) = self.name.split_once('_').unwrap_or((&self.name, ""));
                format!("trn:railway-company:{slug}")
            }
        }
    }

    /// The id of the symbol in the page.
    fn symbol_id(&self) -> String {
        match self.owner {
            LogoOwner::Manufacturer => format!("logo-{}", self.name),
            LogoOwner::RailwayCompany => format!("company-logo-{}", self.name),
        }
    }

    /// The epochs in the name of the file, or `None` for a logo without them.
    pub fn epochs(&self) -> anyhow::Result<Option<EpochRange>> {
        let Some((_, text)) = self
            .name
            .split_once('_')
            .filter(|_| self.owner == LogoOwner::RailwayCompany)
        else {
            return Ok(None);
        };
        let (first, last) = text.split_once('-').unwrap_or((text, text));
        let ordinal = |epoch: &str| {
            epoch
                .to_ascii_uppercase()
                .parse::<BaseEpoch>()
                .map(|epoch| epoch.ordinal())
        };
        match (ordinal(first), ordinal(last)) {
            (Ok(first), Ok(last)) if first <= last => Ok(Some((first, last))),
            _ => anyhow::bail!("logo: `{text}` is not an epoch, or a range such as `iv-v`"),
        }
    }

    /// What is wrong with the logo, if anything.
    pub fn problem(&self) -> Option<String> {
        if let Err(error) = self.epochs() {
            return Some(error.to_string());
        }
        let start = format!("<symbol id=\"{}\" viewBox=\"", self.symbol_id());
        let symbol = self.symbol.trim();
        if !symbol.starts_with(&start) || !symbol.ends_with("</symbol>") {
            return Some(format!("logo: it must be `{start}…\">…</symbol>`"));
        }
        for tag in symbol.split('<').skip(1) {
            let name = tag
                .trim_start_matches('/')
                .split(|letter: char| !letter.is_ascii_alphanumeric())
                .next()
                .unwrap_or_default();
            if !ELEMENTS.contains(&name) {
                return Some(format!("logo: the element `{name}` is not allowed"));
            }
            let is_active = tag.split_whitespace().skip(1).any(|part| {
                let part = part.to_ascii_lowercase();
                part.starts_with("on") || part.contains("href") || part.contains("url(")
            });
            if is_active {
                return Some("logo: handlers and links are not allowed".to_string());
            }
        }
        None
    }
}

macro_rules! embedded_logos {
    ($owner:expr, $folder:literal, [$($name:literal),+ $(,)?]) => {
        [$(SeedLogo {
            owner: $owner,
            name: Cow::Borrowed($name),
            symbol: Cow::Borrowed(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/seed/",
                $folder,
                "/",
                $name,
                ".svg"
            ))),
        }),+]
    };
}

/// The logos that are compiled into the application.
pub fn embedded() -> Vec<SeedLogo> {
    let manufacturers = embedded_logos!(
        LogoOwner::Manufacturer,
        "manufacturer_logos",
        [
            "4mfor",
            "accurail",
            "ace",
            "acme",
            "aellemodelli",
            "agm",
            "ahm",
            "aimx-models",
            "albert-model",
            "almrose",
            "alpenmodel",
            "arnold",
            "artitec",
            "artmodel",
            "aster-model",
            "athearn",
            "atlas-model-railroad-co",
            "atm-antonini",
            "atrf",
            "auhagen",
            "av-d-models",
            "awm",
            "bachmann-europe",
            "bachmann-industries",
            "balboa-scale-models",
            "bavaria",
            "bemo",
            "bettiart",
            "bissel",
            "bitmodel",
            "black-star",
            "blu-model",
            "brawa",
            "brekina",
            "broadway-limited-imports",
            "busch",
            "caterpillar",
            "comofer",
            "con-cor",
            "conti-comoge",
            "dapol",
            "decla",
            "dekas",
            "details-west",
            "djh-modelloco",
            "doc-models",
            "dr-modellbahn",
            "duegi",
            "electrotren",
            "elfer",
            "epm-production",
            "epokemodeller",
            "errezeta",
            "esu",
            "etr",
            "euro-scale",
            "evergreen",
            "exact-trains",
            "faller",
            "fasa-bayard",
            "ferro-suisse",
            "ferrovieit",
            "fleischmann",
            "fora-train",
            "fulgurex",
            "garage-87",
            "gc",
            "genesis",
            "gt",
            "gutzold",
            "hag",
            "heico",
            "heki",
            "heljan",
            "heris",
            "herpa",
            "hf",
            "hobby-trade",
            "hobbytrain",
            "hornby-railways",
            "hrf",
            "humbrol",
            "ibertren",
            "igra-models",
            "italmodel",
            "jaegerndorfer",
            "jouef",
            "kato-precision-railroad-models",
            "key-imports",
            "keyser",
            "kibri",
            "klein",
            "laisdcc",
            "laser",
            "lemaco",
            "lemke",
            "lenz",
            "lepri",
            "level",
            "lgb",
            "liliput",
            "lima-collection",
            "lima-expert",
            "lima-hobby",
            "lineamodel",
            "ls-models",
            "ma-il-treno",
            "mabar",
            "macomo",
            "marklin",
            "marklin-hamo",
            "marklin-scala-z",
            "mehano",
            "merten",
            "metropolitan",
            "mgm",
            "micro-feinmechanik",
            "micrometakit",
            "minitalia",
            "minitrains",
            "mistral",
            "mkb",
            "model-loco",
            "model-power",
            "model71",
            "models-world",
            "mondo-ferroviario",
            "navitren-by-rovida",
            "neo",
            "nme",
            "nmj",
            "noch",
            "norisberghen",
            "olearts",
            "orient-express",
            "oskar",
            "overland-models",
            "peco",
            "perfect-scale-models",
            "pgm",
            "pierre",
            "piko",
            "pirata",
            "pocher",
            "pola",
            "preiser",
            "prodigi-edizioni",
            "proses",
            "proto-2000-series",
            "puravest",
            "r37",
            "rail-top",
            "rail87",
            "ree-modeles",
            "revell",
            "ribu-train",
            "ricko",
            "rietze",
            "rivarossi",
            "rma",
            "rocky-rail",
            "roco",
            "roco-minitanks",
            "rokuhan",
            "romana-modelli",
            "roundhouse",
            "rowa",
            "roxy",
            "sachsen",
            "safer",
            "sagi",
            "seuthe",
            "simplon-model",
            "smf-ag",
            "smtne",
            "sommerfeldt",
            "spectrum",
            "sudexpress",
            "tamodels",
            "tenshodo",
            "tg-trains",
            "tillig",
            "tomix",
            "top-train",
            "trenomodel",
            "trix",
            "uhlenbrock",
            "united",
            "uteca-mfal",
            "viessmann",
            "vitrains",
            "vk-modelle",
            "voith",
            "vollmer",
            "walthers",
            "weinert",
            "welly",
            "wiking",
            "woodland",
            "x-trains",
            "zanatta",
            "zimo",
        ]
    );
    let railway_companies = embedded_logos!(
        LogoOwner::RailwayCompany,
        "railway_company_logos",
        [
            "arst",
            "bdz",
            "br",
            "cd",
            "db",
            "db-cargo",
            "db-cargo-it",
            "db_iii-iv",
            "dsb",
            "fnm",
            "fs",
            "fs_iv-v",
            "fs_vi",
            "fse",
            "fse_vi",
            "mav",
            "mercitalia",
            "network-rail",
            "nmbs-sncb",
            "ns",
            "nsb",
            "ntv",
            "obb",
            "pkp",
            "renfe",
            "renfe_v",
            "rhb",
            "sbb-cargo",
            "sbb-cff-ffs",
            "sj",
            "sncf",
            "tper",
            "trenord",
            "vr",
            "vy",
            "zssk",
        ]
    );
    manufacturers.into_iter().chain(railway_companies).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use std::collections::BTreeSet;
    use std::path::Path;

    fn logo(symbol: &str) -> SeedLogo {
        SeedLogo {
            owner: LogoOwner::Manufacturer,
            name: "first".into(),
            symbol: symbol.to_string().into(),
        }
    }

    fn company_logo(name: &'static str) -> SeedLogo {
        SeedLogo {
            owner: LogoOwner::RailwayCompany,
            name: name.into(),
            symbol: format!(r#"<symbol id="company-logo-{name}" viewBox="0 0 2 1"></symbol>"#)
                .into(),
        }
    }

    #[rstest]
    #[case(LogoOwner::Manufacturer, "manufacturer_logos")]
    #[case(LogoOwner::RailwayCompany, "railway_company_logos")]
    fn it_should_embed_every_file_of_the_folder(#[case] owner: LogoOwner, #[case] folder: &str) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("seed")
            .join(folder);
        let files: BTreeSet<String> = std::fs::read_dir(folder)
            .expect("the folder should be there")
            .map(|entry| {
                entry
                    .expect("a file")
                    .file_name()
                    .into_string()
                    .expect("a name")
            })
            .collect();

        let embedded: BTreeSet<String> = embedded()
            .iter()
            .filter(|logo| logo.owner == owner)
            .map(|logo| format!("{}.svg", logo.name))
            .collect();

        assert_eq!(files, embedded);
    }

    #[rstest]
    #[case("first", None)]
    #[case("first_vi", Some((6, 6)))]
    #[case("first_iv-v", Some((4, 5)))]
    fn it_should_read_the_epochs_of_a_company_logo(
        #[case] name: &'static str,
        #[case] epochs: Option<EpochRange>,
    ) {
        let logo = company_logo(name);

        assert_eq!(logo.problem(), None);
        assert_eq!(logo.owner_id(), "trn:railway-company:first");
        assert_eq!(logo.epochs().expect("the epochs should be read"), epochs);
    }

    #[rstest]
    #[case("first_")]
    #[case("first_vii")]
    #[case("first_v-iv")]
    #[case("first_iv-v-vi")]
    fn it_should_refuse_epochs_that_do_not_exist(#[case] name: &'static str) {
        assert!(company_logo(name).problem().is_some());
    }

    #[test]
    fn it_should_accept_a_symbol_of_shapes() {
        let symbol = r##"<symbol id="logo-first" viewBox="0 0 2 1"><g fill="#fff"><path fill="var(--logo-ink,#000)" d="M0 0"/></g></symbol>"##;

        assert_eq!(logo(symbol).problem(), None);
    }

    #[test]
    fn it_should_refuse_a_symbol_that_is_not_safe_to_show() {
        for body in [
            "<script>alert(1)</script>",
            "<foreignObject/>",
            "<!-- comment -->",
            r#"<path onclick="alert(1)"/>"#,
            r#"<path fill="url(https://example.com)"/>"#,
            r#"<g xlink:href="https://example.com"/>"#,
        ] {
            let symbol = format!(r#"<symbol id="logo-first" viewBox="0 0 2 1">{body}</symbol>"#);
            assert!(logo(&symbol).problem().is_some(), "{body}");
        }
    }

    #[test]
    fn it_should_refuse_the_symbol_of_another_manufacturer() {
        let symbol = r#"<symbol id="logo-second" viewBox="0 0 2 1"></symbol>"#;

        assert!(logo(symbol).problem().is_some());
    }
}

//! The logos of the folder `seed/manufacturer_logos`: one SVG `<symbol>` for each manufacturer.

use std::borrow::Cow;

/// The logo of a manufacturer of the seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedLogo {
    /// The last part of the id of the manufacturer, which is also the name of the file.
    pub slug: Cow<'static, str>,
    pub symbol: Cow<'static, str>,
}

/// What a symbol can be made of. The application puts it into its pages as it is.
const ELEMENTS: [&str; 9] = [
    "symbol", "g", "path", "circle", "ellipse", "rect", "polygon", "polyline", "line",
];

impl SeedLogo {
    pub fn manufacturer_id(&self) -> String {
        format!("trn:manufacturer:{}", self.slug)
    }

    /// What is wrong with the symbol, if anything.
    pub fn problem(&self) -> Option<String> {
        let start = format!("<symbol id=\"logo-{}\" viewBox=\"", self.slug);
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
    ($($slug:literal),+ $(,)?) => {
        vec![$(SeedLogo {
            slug: Cow::Borrowed($slug),
            symbol: Cow::Borrowed(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/seed/manufacturer_logos/",
                $slug,
                ".svg"
            ))),
        }),+]
    };
}

/// The logos that are compiled into the application.
pub fn embedded() -> Vec<SeedLogo> {
    embedded_logos![
        "acme",
        "aimx-models",
        "albert-model",
        "arnold",
        "athearn",
        "bachmann-europe",
        "bachmann-industries",
        "bemo",
        "brawa",
        "dapol",
        "dekas",
        "electrotren",
        "esu",
        "exact-trains",
        "fleischmann",
        "heljan",
        "hornby-railways",
        "igra-models",
        "jaegerndorfer",
        "jouef",
        "kato-precision-railroad-models",
        "lenz",
        "lgb",
        "liliput",
        "ls-models",
        "marklin",
        "peco",
        "piko",
        "ree-modeles",
        "rivarossi",
        "roco",
        "rokuhan",
        "sudexpress",
        "tillig",
        "trix",
        "viessmann",
        "vitrains",
        "walthers",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use std::collections::BTreeSet;
    use std::path::Path;

    fn logo(symbol: &str) -> SeedLogo {
        SeedLogo {
            slug: "first".into(),
            symbol: symbol.to_string().into(),
        }
    }

    #[test]
    fn it_should_embed_every_file_of_the_folder() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("seed/manufacturer_logos");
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
            .map(|logo| format!("{}.svg", logo.slug))
            .collect();

        assert_eq!(files, embedded);
    }

    #[test]
    fn it_should_accept_a_symbol_of_shapes() {
        let symbol = r##"<symbol id="logo-first" viewBox="0 0 2 1"><g fill="#fff"><path d="M0 0"/></g></symbol>"##;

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

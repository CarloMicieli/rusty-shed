//! Builds FTS5 queries from text typed by users.

/// Matches the words starting with `term`, whatever characters it holds.
pub fn fts_prefix_term(term: &str) -> String {
    format!("\"{}\"*", term.replace('"', "\"\""))
}

/// Matches the texts holding all the words of `input`, each as a prefix.
///
/// The input is plain text: FTS5 operators, column filters and quotes have no special meaning.
/// The terms are joined by a space and not by `AND`, which means the same except for a term made
/// only of symbols, like the slash of `E636 / 005`: `AND` would then match nothing.
pub fn to_fts_query(input: &str) -> String {
    input
        .split_whitespace()
        .map(fts_prefix_term)
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_quote_every_word() {
        assert_eq!(to_fts_query("  E.656  OR \"x "), r#""E.656"* "OR"* """x"*"#);
        assert_eq!(to_fts_query("   "), "");
    }
}

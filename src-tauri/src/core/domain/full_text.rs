//! Builds FTS5 queries from text typed by users.

/// Matches the words starting with `term`, whatever characters it holds.
pub fn fts_prefix_term(term: &str) -> String {
    format!("\"{}\"*", term.replace('"', "\"\""))
}

/// Matches the texts holding all the words of `input`, each as a prefix.
pub fn to_fts_query(input: &str) -> String {
    input
        .split_whitespace()
        .map(fts_prefix_term)
        .collect::<Vec<_>>()
        .join(" AND ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_quote_every_word() {
        assert_eq!(
            to_fts_query("  E.656  OR \"x "),
            r#""E.656"* AND "OR"* AND """x"*"#
        );
        assert_eq!(to_fts_query("   "), "");
    }
}

// SPDX-FileCopyrightText: 2026 fairmixes contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Strings only fairmixes has. They live here, not in `Translations`, because that struct lists
//! every key in every language file, so a new key would edit all of them and conflict with every
//! upstream merge. A language without an entry shows the English string.

const RESUME: &[(&str, &str)] = &[
    ("en", "Resume")
];

const RECONNECTING: &[(&str, &str)] = &[
    ("en", "Reconnecting…")
];

fn lookup(table: &'static [(&'static str, &'static str)], language_code: &str) -> &'static str {
    let found = |code: &str| table.iter().find(|(c, _)| c.eq_ignore_ascii_case(code)).map(|(_, s)| *s);

    found(language_code)
        .or_else(|| found(language_code.split('-').next().unwrap_or(language_code)))
        .or_else(|| found("en"))
        .expect("every table has an English entry")
}

/// The listen button's label when the track would continue from a position.
pub fn resume(language_code: &str) -> &'static str {
    lookup(RESUME, language_code)
}

/// The listen button's label while the player is trying to get its audio back after losing the server.
pub fn reconnecting(language_code: &str) -> &'static str {
    lookup(RECONNECTING, language_code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_resume() {
        assert_eq!(resume("en"), "Resume");
    }

    #[test]
    fn english_is_reconnecting() {
        assert_eq!(reconnecting("en"), "Reconnecting…");
        assert_eq!(reconnecting("de"), "Reconnecting…");
    }

    #[test]
    fn a_language_without_an_entry_falls_back_to_english() {
        assert_eq!(resume("de"), "Resume");
        assert_eq!(resume("xx"), "Resume");
    }

    #[test]
    fn a_regional_code_uses_its_language_entry() {
        let table: &'static [(&str, &str)] = &[("en", "Resume"), ("de", "Fortsetzen")];
        assert_eq!(lookup(table, "de-AT"), "Fortsetzen");
        assert_eq!(lookup(table, "DE"), "Fortsetzen");
        assert_eq!(lookup(table, "fr-CA"), "Resume");
    }

    #[test]
    fn every_entry_is_for_a_language_the_crate_has() {
        let known: Vec<_> = crate::all_languages().iter().map(|l| l.code.to_ascii_lowercase()).collect();
        for (code, _) in RESUME.iter().chain(RECONNECTING) {
            assert!(known.contains(&code.to_ascii_lowercase()), "{code} is not a language of this crate");
        }
    }
}

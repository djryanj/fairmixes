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

const OFFLINE_CLEARED: &[(&str, &str)] = &[
    ("en", "The browser removed the saved copy. Save it again to listen offline.")
];

const OFFLINE_DOWNLOAD: &[(&str, &str)] = &[
    ("en", "Save for offline listening")
];

const OFFLINE_DOWNLOADING: &[(&str, &str)] = &[
    ("en", "Saving… {xxx}%")
];

const OFFLINE_LIST_HEADING: &[(&str, &str)] = &[
    ("en", "Saved for offline listening")
];

const OFFLINE_PAUSED: &[(&str, &str)] = &[
    ("en", "Saving paused at {xxx}.")
];

const OFFLINE_READY: &[(&str, &str)] = &[
    ("en", "Saved for offline listening ({xxx}).")
];

const OFFLINE_REMOVE: &[(&str, &str)] = &[
    ("en", "Remove saved copy")
];

const OFFLINE_RESUME: &[(&str, &str)] = &[
    ("en", "Continue saving")
];

const OFFLINE_STALE: &[(&str, &str)] = &[
    ("en", "A newer version of this mix is online.")
];

const OFFLINE_UNAVAILABLE: &[(&str, &str)] = &[
    ("en", "This mix is not available offline.")
];

const OFFLINE_UPDATE: &[(&str, &str)] = &[
    ("en", "Update saved copy")
];

const OFFLINE_SAVE: &[(&str, &str)] = &[
    ("en", "Save offline")
];

const OFFLINE_SAVED: &[(&str, &str)] = &[
    ("en", "Saved")
];

const OFFLINE_CLOSE: &[(&str, &str)] = &[
    ("en", "Close")
];

const OFFLINE_UPDATE_AVAILABLE: &[(&str, &str)] = &[
    ("en", "Update available")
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

/// Labels and messages of the offline listening feature ("saved", not "downloaded": the site already has Downloads, files for keeping) (the {xxx} placeholder is a number or size).
pub fn offline_cleared(language_code: &str) -> &'static str {
    lookup(OFFLINE_CLEARED, language_code)
}

pub fn offline_download(language_code: &str) -> &'static str {
    lookup(OFFLINE_DOWNLOAD, language_code)
}

pub fn offline_downloading(language_code: &str) -> &'static str {
    lookup(OFFLINE_DOWNLOADING, language_code)
}

pub fn offline_list_heading(language_code: &str) -> &'static str {
    lookup(OFFLINE_LIST_HEADING, language_code)
}

pub fn offline_paused(language_code: &str) -> &'static str {
    lookup(OFFLINE_PAUSED, language_code)
}

pub fn offline_ready(language_code: &str) -> &'static str {
    lookup(OFFLINE_READY, language_code)
}

pub fn offline_remove(language_code: &str) -> &'static str {
    lookup(OFFLINE_REMOVE, language_code)
}

pub fn offline_resume(language_code: &str) -> &'static str {
    lookup(OFFLINE_RESUME, language_code)
}

pub fn offline_stale(language_code: &str) -> &'static str {
    lookup(OFFLINE_STALE, language_code)
}

pub fn offline_unavailable(language_code: &str) -> &'static str {
    lookup(OFFLINE_UNAVAILABLE, language_code)
}

pub fn offline_update(language_code: &str) -> &'static str {
    lookup(OFFLINE_UPDATE, language_code)
}

pub fn offline_save(language_code: &str) -> &'static str {
    lookup(OFFLINE_SAVE, language_code)
}

pub fn offline_saved(language_code: &str) -> &'static str {
    lookup(OFFLINE_SAVED, language_code)
}

pub fn offline_close(language_code: &str) -> &'static str {
    lookup(OFFLINE_CLOSE, language_code)
}

pub fn offline_update_available(language_code: &str) -> &'static str {
    lookup(OFFLINE_UPDATE_AVAILABLE, language_code)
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
    fn offline_strings_keep_their_placeholders_in_english() {
        assert!(offline_ready("en").contains("{xxx}"));
        assert!(offline_downloading("fr").contains("{xxx}"));
        assert!(offline_paused("en").contains("{xxx}"));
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
        for (code, _) in RESUME.iter().chain(RECONNECTING).chain(OFFLINE_READY) {
            assert!(known.contains(&code.to_ascii_lowercase()), "{code} is not a language of this crate");
        }
    }
}

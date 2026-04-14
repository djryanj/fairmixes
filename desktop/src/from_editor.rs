// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    CoverGenerator,
    DownloadAccess,
    DownloadCodes,
    Flag,
    MultilineString,
    Permalink,
    PlatformIntegration,
    Presentation,
    Price,
    SiteUrl,
    StreamingQuality,
    Synopsis,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    TrackNumbering,
    Waveforms
};

/// Note that we expect the passed string to be valid for conversion, i.e. all
/// implementation of FromEditor assume that the provided value has been
/// (positively) validated already before passing.
pub trait FromEditor {
    fn from_editor(string: &str) -> Self;
}

impl FromEditor for bool {
    /// Ensure only "true" or "false" are passed to this, everything else is
    /// not supported/specified.
    fn from_editor(string: &str) -> bool {
        match string {
            "true" => true,
            "false" => false,
            _ => unimplemented!()
        }
    }
}

impl FromEditor for CoverGenerator {
    fn from_editor(string: &str) -> CoverGenerator {
        CoverGenerator::try_from(string).unwrap()
    }
}

impl FromEditor for DownloadAccess {
    fn from_editor(string: &str) -> DownloadAccess {
        DownloadAccess::try_from(string).unwrap()
    }
}

impl FromEditor for DownloadCodes {
    fn from_editor(string: &str) -> DownloadCodes {
        DownloadCodes::from_multiline_unchecked(string)
    }
}

impl FromEditor for Flag {
    /// Somewhat of a special case: When we invoke this, we already validated
    /// the input value to be non-empty (which is all the information present
    /// in a flag), hence the output here is entirely independent of the
    /// passed parameter - it always produces a flag.
    fn from_editor(_string: &str) -> Flag {
        Flag
    }
}

impl FromEditor for MultilineString {
    fn from_editor(string: &str) -> MultilineString {
        MultilineString::new(string)
    }
}

impl FromEditor for Permalink {
    fn from_editor(string: &str) -> Permalink {
        Permalink::new_unchecked(string)
    }
}

impl FromEditor for PlatformIntegration {
    fn from_editor(string: &str) -> PlatformIntegration {
        PlatformIntegration::try_from(string).unwrap()
    }
}

impl FromEditor for Presentation {
    fn from_editor(string: &str) -> Presentation {
        Presentation::try_from(string).unwrap()
    }
}

impl FromEditor for Price {
    fn from_editor(string: &str) -> Price {
        Price::try_from(string).unwrap()
    }
}

impl FromEditor for SiteUrl {
    fn from_editor(string: &str) -> SiteUrl {
        SiteUrl::parse(string).unwrap()
    }
}

impl FromEditor for StreamingQuality {
    fn from_editor(string: &str) -> StreamingQuality {
        StreamingQuality::try_from(string).unwrap()
    }
}

impl FromEditor for String {
    fn from_editor(string: &str) -> String {
        String::from(string)
    }
}

impl FromEditor for Synopsis {
    fn from_editor(string: &str) -> Synopsis {
        Synopsis::try_from(string).unwrap()
    }
}

impl FromEditor for ThemeFont {
    fn from_editor(string: &str) -> ThemeFont {
        ThemeFont::try_from(string).unwrap()
    }
}

impl FromEditor for ThemeMode {
    fn from_editor(string: &str) -> ThemeMode {
        ThemeMode::try_from(string).unwrap()
    }
}

impl FromEditor for TrackNumbering {
    fn from_editor(string: &str) -> TrackNumbering {
        TrackNumbering::try_from(string).unwrap()
    }
}

impl FromEditor for ThemePaint {
    fn from_editor(string: &str) -> ThemePaint {
        // TODO: Implement
        todo!()
    }
}

impl FromEditor for u32 {
    fn from_editor(string: &str) -> u32 {
        string.parse().unwrap()
    }
}

impl FromEditor for Vec<String> {
    fn from_editor(string: &str) -> Vec<String> {
        string
            .lines()
            .filter_map(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    None
                } else {
                    Some(line_trimmed.to_string())
                }
            })
            .collect::<Vec<_>>()
    }
}

impl FromEditor for Waveforms {
    fn from_editor(string: &str) -> Waveforms {
        Waveforms::try_from(string).unwrap()
    }
}

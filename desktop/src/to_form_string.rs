// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::NaiveDate;
use slint::SharedString;

use faircamp_core::{
    CoverGenerator,
    DownloadAccess,
    DownloadCodes,
    DownloadFormat,
    DownloadLinks,
    Flag,
    ImageReference,
    MultilineString,
    Permalink,
    PlatformIntegration,
    PodcastCategory,
    Presentation,
    Price,
    SiteUrl,
    StreamingQuality,
    Synopsis,
    TagAgenda,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    TrackNumbering,
    Waveforms
};

pub trait ToEditorVecString {
    fn to_editor_vec_string(&self) -> Vec<SharedString>;
}

pub trait ToFormString {
    fn to_form_string(&self) -> SharedString;
}

impl ToFormString for CoverGenerator {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditorVecString for DownloadCodes {
    fn to_editor_vec_string(&self) -> Vec<SharedString> {
        self.0
            .iter()
            .map(|string| string.into())
            .collect::<Vec<_>>()
    }
}

impl ToEditorVecString for Vec<String> {
    fn to_editor_vec_string(&self) -> Vec<SharedString> {
        self
            .iter()
            .map(|string| string.into())
            .collect::<Vec<_>>()
    }
}

impl ToFormString for bool {
    fn to_form_string(&self) -> SharedString {
        if *self {
            SharedString::from("true")
        } else {
            SharedString::from("false")
        }
    }
}

impl ToFormString for DownloadAccess {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToFormString for DownloadCodes {
    fn to_form_string(&self) -> SharedString {
        self.0
            .iter()
            .map(|string| string.to_string())
            .collect::<Vec<_>>()
            // TODO: Shouldn't this be \n now already? (we implemented this?)
            .join(",")
            .into()
    }
}

impl ToFormString for DownloadLinks {
    fn to_form_string(&self) -> SharedString {
        self.0
            .iter()
            .map(|string| string.to_string())
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    }
}

impl ToFormString for Flag {
    fn to_form_string(&self) -> SharedString {
        SharedString::from("checked")
    }
}

impl ToFormString for ImageReference {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(&self.user_path)
    }
}

impl ToFormString for MultilineString {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.content.as_str())
    }
}

impl ToFormString for NaiveDate {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(&self.to_string())
    }
}

impl ToFormString for Permalink {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.value.as_str())
    }
}

impl ToFormString for PlatformIntegration {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToFormString for PodcastCategory {
    fn to_form_string(&self) -> SharedString {
        let category = &self.category;

        if let Some(subcategory) = &self.subcategory {
            let encoded = format!("{category}/{subcategory}");
            SharedString::from(encoded.as_str())
        } else {
            SharedString::from(category)
        }
    }
}

impl ToFormString for Presentation {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToFormString for Price {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(&self.user_representation)
    }
}

impl ToFormString for SiteUrl {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(&self.user_representation)
    }
}

impl ToFormString for StreamingQuality {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToFormString for String {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.as_str())
    }
}

impl ToFormString for Synopsis {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.content.as_str())
    }
}

impl ToFormString for TagAgenda {
    fn to_form_string(&self) -> SharedString {
        // TODO: Figure out implementation
        SharedString::from("")
    }
}

impl ToFormString for ThemeFont {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToFormString for ThemeMode {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToFormString for ThemePaint {
    fn to_form_string(&self) -> SharedString {
        // TODO: Implement
        SharedString::from("TODO")
    }
}

impl ToFormString for TrackNumbering {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToFormString for Vec<DownloadFormat> {
    fn to_form_string(&self) -> SharedString {
        self
            .iter()
            .map(|download_format| download_format.key().to_string())
            .collect::<Vec<_>>()
            .join(",")
            .into()
    }
}

// TODO: Right now this serves as a blanket serialization for who knows what,
// without any generic, water-proof encoding/escaping to separate string
// content from the separator character. Follow up soon-ish as the final
// interface architecture for 2.0 settles
impl ToFormString for Vec<String> {
    fn to_form_string(&self) -> SharedString {
        self
            .iter()
            .map(|string| string.to_string())
            .collect::<Vec<_>>()
            .join(",")
            .into()
    }
}

impl ToFormString for u32 {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(&self.to_string())
    }
}

impl ToFormString for Waveforms {
    fn to_form_string(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

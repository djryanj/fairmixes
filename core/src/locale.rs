// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-FileCopyrightText: 2024 Damian Szetela
// SPDX-FileCopyrightText: 2023 Harald Eilertsen
// SPDX-FileCopyrightText: 2023 Deborah Pickett
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::Locale as ChronoLocale;

use faircamp_translations::{
    CA,
    CY,
    DA,
    DE,
    EN,
    ES,
    FI,
    FR,
    HE,
    IT,
    JA,
    LT,
    NB,
    NL,
    PL,
    PT_PT,
    RU,
    SR_CYRL,
    SR_LATN,
    SV,
    TR,
    UK,
    ZH_HANS_CN,
    ZH_HANT_TW
};
use faircamp_translations::Translations;

#[derive(Clone, Debug)]
pub struct Locale {
    /// A locale specific to the chrono crate, which we use for localized
    /// formatting of dates
    pub chrono_locale: ChronoLocale,
    /// Language code such as "en", "de" etc.
    /// This is notably used in the lang attribute on the html tag on all
    /// generated pages, and should therefore conform to BCP 78 (for reference
    /// see https://datatracker.ietf.org/doc/html/rfc5646 and/or the more general
    /// https://developer.mozilla.org/en-US/docs/Web/HTML/Global_attributes/lang).
    pub language_code: String,
    pub text_direction: TextDirection,
    pub translations: Translations,
}

#[derive(Clone, Debug)]
pub enum TextDirection {
    Ltr,
    Rtl
}

impl Locale {
    pub fn default() -> Locale {
        Locale::new(ChronoLocale::en_US, "en", EN, TextDirection::Ltr)
    }

    /// Chrono locale constants for new languages or corrections can be looked
    /// up at https://docs.rs/chrono/latest/chrono/enum.Locale.html
    pub fn from_code(language_code: &str) -> Locale {
        match language_code {
            "ca" => Locale::new(ChronoLocale::ca_ES, "ca", CA, TextDirection::Ltr),
            "cy" => Locale::new(ChronoLocale::cy_GB, "cy", CY, TextDirection::Ltr),
            "da" => Locale::new(ChronoLocale::da_DK, "da", DA, TextDirection::Ltr),
            "de" => Locale::new(ChronoLocale::de_AT, "de", DE, TextDirection::Ltr),
            "en" => Locale::new(ChronoLocale::en_US, "en", EN, TextDirection::Ltr),
            "es" => Locale::new(ChronoLocale::es_ES, "es", ES, TextDirection::Ltr),
            "fi" => Locale::new(ChronoLocale::fi_FI, "fi", FI, TextDirection::Ltr),
            "fr" => Locale::new(ChronoLocale::fr_FR, "fr", FR, TextDirection::Ltr),
            "he" => Locale::new(ChronoLocale::he_IL, "he", HE, TextDirection::Rtl),
            "it" => Locale::new(ChronoLocale::it_IT, "it", IT, TextDirection::Ltr),
            "ja" => Locale::new(ChronoLocale::ja_JP, "ja", JA, TextDirection::Ltr),
            "lt" => Locale::new(ChronoLocale::lt_LT, "lt", LT, TextDirection::Ltr),
            "nb" => Locale::new(ChronoLocale::nb_NO, "nb", NB, TextDirection::Ltr),
            "nl" => Locale::new(ChronoLocale::nl_NL, "nl", NL, TextDirection::Ltr),
            "pl" => Locale::new(ChronoLocale::pl_PL, "pl", PL, TextDirection::Ltr),
            "pt-pt" => Locale::new(ChronoLocale::pt_PT, "pt-pt", PT_PT, TextDirection::Ltr),
            "ru" => Locale::new(ChronoLocale::ru_RU, "ru", RU, TextDirection::Ltr),
            "sr-cyrl" => Locale::new(ChronoLocale::sr_RS, "sr-cyrl", SR_CYRL, TextDirection::Ltr),
            "sr-latn" => Locale::new(ChronoLocale::sr_RS_latin, "sr-latn", SR_LATN, TextDirection::Ltr),
            "sv" => Locale::new(ChronoLocale::sv_SE, "sv", SV, TextDirection::Ltr),
            "tr" => Locale::new(ChronoLocale::tr_TR, "tr", TR, TextDirection::Ltr),
            "uk" => Locale::new(ChronoLocale::uk_UA, "uk", UK, TextDirection::Ltr),
            "zh-hans-cn" => Locale::new(ChronoLocale::zh_CN, "zh-hans-cn", ZH_HANS_CN, TextDirection::Ltr),
            "zh-hant-tw" => Locale::new(ChronoLocale::zh_TW, "zh-hant-tw", ZH_HANT_TW, TextDirection::Ltr),
            _ => Locale::new(ChronoLocale::en_US, language_code, EN, TextDirection::from_code(language_code))
        }
    }

    pub fn keys() -> Locale {
        Locale::new(ChronoLocale::en_US, "en", Translations::KEYS, TextDirection::Ltr)
    }

    fn new(
        chrono_locale: ChronoLocale,
        language_code: impl Into<String>,
        translations: Translations,
        text_direction: TextDirection
    ) -> Locale {
        Locale {
            chrono_locale,
            language_code: language_code.into(),
            text_direction,
            translations
        }
    }
}

impl TextDirection {
    /// Language codes compiled based on these (slightly diverging) lists:
    /// - https://meta.wikimedia.org/wiki/Template:List_of_language_names_ordered_by_code
    /// - https://localizejs.com/articles/localizing-for-right-to-left-languages-the-issues-to-consider/
    /// - https://lingohub.com/blog/right-to-left-vs-left-to-right
    /// - https://localizely.com/iso-639-1-list/
    pub fn from_code(language_code: &str) -> TextDirection {
        match language_code {
            "ar" |
            "arc" |
            "arz" |
            "ckb" |
            "dv" |
            "fa" |
            "ha" |
            "he" |
            "khw" |
            "ks" |
            "ku" |
            "ps" |
            "sd" |
            "ur" |
            "uz_AF" |
            "yi" => TextDirection::Rtl,
            _ => TextDirection::Ltr
        }
    }

    pub fn is_rtl(&self) -> bool {
        match self {
            TextDirection::Ltr => false,
            TextDirection::Rtl => true
        }
    }
}

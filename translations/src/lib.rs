// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

mod fairmixes;
mod translation;
mod translations;

mod ca;
mod cy;
mod de;
mod da;
mod en;
mod es;
mod fi;
mod fr;
mod he;
mod it;
mod ja;
mod lt;
mod nb;
mod nl;
mod pl;
mod pt_pt;
mod ru;
mod sr_cyrl;
mod sr_latn;
mod sv;
mod tr;
mod uk;
mod zh_hans_cn;
mod zh_hant_tw;

pub use ca::CA;
pub use cy::CY;
pub use da::DA;
pub use de::DE;
pub use en::EN;
pub use es::ES;
pub use fi::FI;
pub use fr::FR;
pub use he::HE;
pub use it::IT;
pub use ja::JA;
pub use lt::LT;
pub use nb::NB;
pub use nl::NL;
pub use pl::PL;
pub use pt_pt::PT_PT;
pub use ru::RU;
pub use sr_cyrl::SR_CYRL;
pub use sr_latn::SR_LATN;
pub use sv::SV;
pub use tr::TR;
pub use uk::UK;
pub use zh_hans_cn::ZH_HANS_CN;
pub use zh_hant_tw::ZH_HANT_TW;

pub use fairmixes::reconnecting as fairmixes_reconnecting;
pub use fairmixes::offline_cleared as fairmixes_offline_cleared;
pub use fairmixes::offline_download as fairmixes_offline_download;
pub use fairmixes::offline_downloading as fairmixes_offline_downloading;
pub use fairmixes::offline_list_heading as fairmixes_offline_list_heading;
pub use fairmixes::offline_paused as fairmixes_offline_paused;
pub use fairmixes::offline_ready as fairmixes_offline_ready;
pub use fairmixes::offline_close as fairmixes_offline_close;
pub use fairmixes::offline_save as fairmixes_offline_save;
pub use fairmixes::offline_saved as fairmixes_offline_saved;
pub use fairmixes::offline_update_available as fairmixes_offline_update_available;
pub use fairmixes::offline_remove as fairmixes_offline_remove;
pub use fairmixes::offline_resume as fairmixes_offline_resume;
pub use fairmixes::offline_stale as fairmixes_offline_stale;
pub use fairmixes::offline_unavailable as fairmixes_offline_unavailable;
pub use fairmixes::offline_update as fairmixes_offline_update;
pub use fairmixes::resume as fairmixes_resume;
pub use translation::Translation;
pub use translations::Translations;

pub fn all_languages() -> Vec<LabelledTranslations> {
    vec![
        LabelledTranslations { code: "ca", name: "Catalan", translations: CA },
        LabelledTranslations { code: "cy", name: "Welsh", translations: CY },
        LabelledTranslations { code: "da", name: "Danish", translations: DA },
        LabelledTranslations { code: "de", name: "German", translations: DE },
        LabelledTranslations { code: "en", name: "English", translations: EN },
        LabelledTranslations { code: "es", name: "Spanish", translations: ES },
        LabelledTranslations { code: "fi", name: "Finnish", translations: FI },
        LabelledTranslations { code: "fr", name: "French", translations: FR },
        LabelledTranslations { code: "he", name: "Hebrew", translations: HE },
        LabelledTranslations { code: "it", name: "Italian", translations: IT },
        LabelledTranslations { code: "ja", name: "Japanese", translations: JA },
        LabelledTranslations { code: "lt", name: "Lithuanian", translations: LT },
        LabelledTranslations { code: "nb", name: "Norwegian Bokmål", translations: NB },
        LabelledTranslations { code: "nl", name: "Dutch", translations: NL },
        LabelledTranslations { code: "pl", name: "Polish", translations: PL },
        LabelledTranslations { code: "pt-pt", name: "Portuguese (European)", translations: PT_PT },
        LabelledTranslations { code: "ru", name: "Russian", translations: RU },
        LabelledTranslations { code: "sr-cyrl", name: "Serbian (Cyrillic)", translations: SR_CYRL },
        LabelledTranslations { code: "sr-latn", name: "Serbian (Latin)", translations: SR_LATN },
        LabelledTranslations { code: "sv", name: "Swedish", translations: SV },
        LabelledTranslations { code: "tr", name: "Turkish", translations: TR },
        LabelledTranslations { code: "uk", name: "Ukrainian", translations: UK },
        LabelledTranslations { code: "zh_hans_cn", name: "Chinese (Simplified, Mandarin, Mainland China)", translations: ZH_HANS_CN },
        LabelledTranslations { code: "zh_hant_tw", name: "Chinese (Traditional, Mandarin, Taiwan)", translations: ZH_HANT_TW }
    ]
}

pub fn new_language() -> LabelledTranslations {
    LabelledTranslations { code: "..", name: "New Language", translations: Translations::UNTRANSLATED }
}

pub struct LabelledTranslations {
    pub code: &'static str,
    pub name: &'static str,
    pub translations: Translations
}

#[test]
fn check_translations() {
    use sanitize_filename::sanitize;

    const LOCALES: &[Translations] = &[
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
        TR
    ];

    for translations in LOCALES {
        // Ensure translations that should contain replacable placeholders
        // contain all that they are supposed to
        assert!(&translations.audio_player_widget_for_xxx.contains("{title}"));
        assert!(&translations.javascript_is_disabled_listen_at_xxx.contains("{link}"));
        assert!(&translations.nothing_found_for_xxx.contains("{query}"));
        assert!(&translations.player_open_playing_xxx.contains("{title}"));
        assert!(&translations.player_open_with_xxx.contains("{title}"));
        assert!(&translations.redirecting_to_xxx.contains("{url}"));
        assert!(&translations.showing_xxx_results_for_xxx.contains("{count}"));
        assert!(&translations.showing_xxx_results_for_xxx.contains("{query}"));
        assert!(&translations.unlock_manual_instructions.contains("{downloads_permalink}"));
        assert!(&translations.unlock_manual_instructions.contains("{index_suffix}"));
        assert!(&translations.unlock_manual_instructions.contains("{page_hash}"));
        assert!(&translations.unlock_manual_instructions.contains("{unlock_permalink}"));
        assert!(&translations.up_to_xxx.contains("{xxx}"));
        assert!(&translations.xxx_and_others.contains("{xxx}"));
        assert!(&translations.xxx_and_others.contains("{others_link_attributes}"));
        assert!(&translations.xxx_hours.contains("{xxx}"));
        assert!(&translations.xxx_minutes.contains("{xxx}"));
        assert!(&translations.xxx_or_more.contains("{xxx}"));
        assert!(&translations.xxx_seconds.contains("{xxx}"));

        let disallowed_char = |c: char| !c.is_ascii_alphanumeric() && c != '-';

        // Ensure that translated permalinks adhere to the character usage
        // constraints (alphanumeric plus dashes)
        assert!(!&translations.downloads_permalink.contains(disallowed_char));
        assert!(!&translations.image_descriptions_permalink.contains(disallowed_char));
        assert!(!&translations.purchase_permalink.contains(disallowed_char));
        assert!(!&translations.subscribe_permalink.contains(disallowed_char));
        assert!(!&translations.unlock_permalink.contains(disallowed_char));

        // The translation for "Extras" must be file-system safe because we interpolate
        // it into the track extras directory names when be build zip archives for releases.
        assert!(*translations.extras == sanitize(*translations.extras));
    }
}

// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::{DownloadFormat, Feeds};

use crate::LabelsAndValues;

impl LabelsAndValues {
    pub fn from_download_formats() -> LabelsAndValues {
        let mut labels = Vec::new();
        let mut values = Vec::new();

        for download_format in DownloadFormat::ALL_FORMATS {
            let string: &str = download_format.into();

            labels.push(download_format.user_label().into());
            values.push(string.into());
        }

        LabelsAndValues::new(labels, values)
    }

    pub fn from_feed_types() -> LabelsAndValues {
        let mut labels = Vec::new();
        let mut values = Vec::new();

        for feed in Feeds::ALL_TYPES {
            let string: &str = feed.into();

            labels.push(feed.label().into());
            values.push(string.into());
        }

        LabelsAndValues::new(labels, values)
    }

    pub fn from_faircamp_translations() -> LabelsAndValues {
        let mut labels = Vec::new();
        let mut values = Vec::new();

        let mut all_languages = faircamp_translations::all_languages();

        all_languages.sort_by_key(|language| language.name);

        for language in all_languages {
            labels.push(language.name.into());
            values.push(language.code.into());
        }

        LabelsAndValues::new(labels, values)
    }

    fn new(
        labels: Vec<SharedString>,
        values: Vec<SharedString>
    ) -> LabelsAndValues {
        LabelsAndValues {
            labels: ModelRc::from(Rc::new(VecModel::from(labels))),
            values: ModelRc::from(Rc::new(VecModel::from(values)))
        }
    }
}

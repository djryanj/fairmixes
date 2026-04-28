// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use faircamp_core::{DownloadFormat};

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

        LabelsAndValues {
            labels: ModelRc::from(Rc::new(VecModel::from(labels))),
            values: ModelRc::from(Rc::new(VecModel::from(values)))
        }
    }

    pub fn from_faircamp_translations() -> LabelsAndValues {
        let mut labels = Vec::new();
        let mut values = Vec::new();

        for language in faircamp_translations::all_languages() {
            labels.push(language.name.into());
            values.push(language.code.into());
        }

        LabelsAndValues {
            labels: ModelRc::from(Rc::new(VecModel::from(labels))),
            values: ModelRc::from(Rc::new(VecModel::from(values)))
        }
    }
}

// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use crate::{
    ToEditorVecString,
    ValidVecStringData
};

impl ValidVecStringData {
    pub fn from_valid(
        line_number: Option<u32>,
        values: &impl ToEditorVecString
    ) -> ValidVecStringData {
        let values = values.to_editor_vec_string();

        ValidVecStringData {
            line_number: line_number.unwrap_or(0) as i32,
            values: ModelRc::from(Rc::new(VecModel::from(values))),
        }
    }
}

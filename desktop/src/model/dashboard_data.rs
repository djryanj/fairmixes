// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use faircamp_core::Site;

use crate::{DashboardData, GuiContext, LastBuildData};

impl DashboardData {
     pub fn from(
        gui_context: &GuiContext,
        site: &Site
    ) -> DashboardData {
        let check = site.check();

        let criticals = check.criticals
            .iter()
            .map(|error| error.into())
            .collect::<Vec<_>>();

        let errors = check.errors
            .iter()
            // TODO: Utilize the entire Error (i.e. create a matching "ErrorData"
            // struct on the slint side and pass and use that)
            .map(|error| error.text().into())
            .collect::<Vec<_>>();

        let recommendations = check.recommendations
            .iter()
            .map(|recommendation| recommendation.into())
            .collect::<Vec<_>>();

        let warnings = check.warnings
            .iter()
            .map(|warning| warning.into())
            .collect::<Vec<_>>();

        let last_build = if let Some(last_build) = &*gui_context.last_build.lock().unwrap() {
            LastBuildData::from(last_build)
        } else {
            LastBuildData::none()
        };

        DashboardData {
            criticals: ModelRc::from(Rc::new(VecModel::from(criticals))),
            errors: ModelRc::from(Rc::new(VecModel::from(errors))),
            last_build,
            recommendations: ModelRc::from(Rc::new(VecModel::from(recommendations))),
            warnings: ModelRc::from(Rc::new(VecModel::from(warnings)))
        }
    }
}

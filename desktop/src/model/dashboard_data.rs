// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use faircamp_core::Site;

use crate::DashboardData;

impl DashboardData {
     pub fn from(site: &Site) -> DashboardData {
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

        DashboardData {
            criticals: ModelRc::from(Rc::new(VecModel::from(criticals))),
            errors: ModelRc::from(Rc::new(VecModel::from(errors))),
            recommendations: ModelRc::from(Rc::new(VecModel::from(recommendations))),
            warnings: ModelRc::from(Rc::new(VecModel::from(warnings)))
        }
     }
}

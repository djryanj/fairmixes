// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use faircamp_core::{Context, Site};

use crate::DashboardData;

impl DashboardData {
     pub fn from(context: &Context, site: &Site) -> DashboardData {
        let check = site.check();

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

        let unrecoverable_errors = check.unrecoverable_errors
            .iter()
            .map(|error| error.into())
            .collect::<Vec<_>>();

        DashboardData {
            errors: ModelRc::from(Rc::new(VecModel::from(errors))),
            recommendations: ModelRc::from(Rc::new(VecModel::from(recommendations))),
            unrecoverable_errors: ModelRc::from(Rc::new(VecModel::from(unrecoverable_errors))),
        }
     }
}

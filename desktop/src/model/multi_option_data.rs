// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use faircamp_core::{
    MultiDefaultChain,
    Scoping,
    Setting
};

use crate::{
    Id,
    InvalidOptionData,
    MultiDefaultChainLinkData,
    MultiOptionData,
    ToFormString
};

impl MultiOptionData {
    pub fn with_default_chain<S: Scoping, T: ToFormString>(
        default_chain: &MultiDefaultChain<T>,
        id: Id,
        setting: &Setting<S, T>
    ) -> MultiOptionData {
        let default_chain = default_chain.chain
            .iter()
            .map(|default_chain_link| MultiDefaultChainLinkData::from(default_chain_link))
            .collect::<Vec<_>>();

        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting.values()
            .into_iter()
            .map(|value| value.to_form_string())
            .collect::<Vec<_>>();

        MultiOptionData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(default_chain))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }

    pub fn without_default_chain<S: Scoping, T: ToFormString>(
        id: Id,
        setting: &Setting<S, T>
    ) -> MultiOptionData {
        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting.values()
            .into_iter()
            .map(|value| value.to_form_string())
            .collect::<Vec<_>>();

        MultiOptionData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(Vec::new()))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }
}

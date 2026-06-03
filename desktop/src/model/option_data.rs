// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use faircamp_core::{
    DefaultChain,
    Scoping,
    Setting
};

use crate::{
    DefaultChainLinkData,
    Id,
    InvalidOptionData,
    OptionData,
    ToEditor
};

impl OptionData {
    pub fn with_default_chain_and_system_default<S: Scoping, T: ToEditor>(
        default_chain: &DefaultChain<T>,
        id: Id,
        setting: &Setting<S, T>,
        system_default: Option<T>
    ) -> OptionData {
        let mut default_chain = default_chain.chain
            .iter()
            .map(|default_chain_link| DefaultChainLinkData::from(default_chain_link))
            .collect::<Vec<_>>();

        if default_chain.is_empty() && let Some(value) = system_default {
            default_chain.push(DefaultChainLinkData::from_system_default(value));
        }

        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting
            .values()
            .into_iter()
            .map(|value| value.to_editor())
            .collect::<Vec<_>>();

        OptionData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(default_chain))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }

    pub fn with_default_chain_and_tag_default<S: Scoping, T: ToEditor>(
        default_chain: &DefaultChain<T>,
        id: Id,
        setting: &Setting<S, T>,
        tag_default: Option<&T>
    ) -> OptionData {
        let mut default_chain_with_tag = match tag_default {
            Some(value) => vec![DefaultChainLinkData::from_tag(value)],
            None => Vec::new()
        };

        for default_chain_link in &default_chain.chain {
            default_chain_with_tag.push(DefaultChainLinkData::from(default_chain_link));
        }

        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting
            .values()
            .into_iter()
            .map(|value| value.to_editor())
            .collect::<Vec<_>>();

        OptionData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(default_chain_with_tag))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }

    pub fn with_system_default<S: Scoping, T: ToEditor>(
        id: Id,
        setting: &Setting<S, T>,
        system_default: Option<T>
    ) -> OptionData where {
        let default_chain = match system_default {
            Some(value) => vec![DefaultChainLinkData::from_system_default(value)],
            None => Vec::new()
        };

        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting
            .values()
            .into_iter()
            .map(|value| value.to_editor())
            .collect::<Vec<_>>();

        OptionData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(default_chain))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }

    pub fn with_tag_default<S: Scoping, T: ToEditor>(
        default: Option<&T>,
        id: Id,
        setting: &Setting<S, T>
    ) -> OptionData {
        let default_chain = match default {
            Some(value) => vec![DefaultChainLinkData::from_tag(value)],
            None => Vec::new()
        };

        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting
            .values()
            .into_iter()
            .map(|value| value.to_editor())
            .collect::<Vec<_>>();

        OptionData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(default_chain))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }

    pub fn without_any_defaults<S: Scoping, T: ToEditor>(
        id: Id,
        setting: &Setting<S, T>
    ) -> OptionData where {
        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting
            .values()
            .into_iter()
            .map(|value| value.to_editor())
            .collect::<Vec<_>>();

        OptionData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(Vec::new()))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }
}

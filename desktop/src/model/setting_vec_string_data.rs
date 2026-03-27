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
    SettingVecStringData,
    ToEditorVecString,
    ToFormString,
    ValidVecStringData
};

impl SettingVecStringData {
    pub fn with_default_chain2<S: Scoping, T: ToEditorVecString + ToFormString>(
        default_chain: &DefaultChain<T>,
        id: Id,
        setting: &Setting<S, T>,
        system_default: Option<T>
    ) -> SettingVecStringData {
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
            .values_with_line_numbers()
            .into_iter()
            .map(|(line_number, value)| ValidVecStringData::from_valid(line_number, value))
            .collect::<Vec<_>>();

        SettingVecStringData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(default_chain))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }

    pub fn with_default_chain<S: Scoping, T: ToEditorVecString + ToFormString>(
        default_chain: &DefaultChain<T>,
        id: Id,
        setting: &Setting<S, T>
    ) -> SettingVecStringData {
        let default_chain = default_chain.chain
            .iter()
            .map(|default_chain_link| DefaultChainLinkData::from(default_chain_link))
            .collect::<Vec<_>>();

        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting
            .values_with_line_numbers()
            .into_iter()
            .map(|(line_number, value)| ValidVecStringData::from_valid(line_number, value))
            .collect::<Vec<_>>();

        SettingVecStringData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(default_chain))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }

    pub fn without_default_chain2<S: Scoping, T: ToEditorVecString + ToFormString>(
        id: Id,
        setting: &Setting<S, T>,
        system_default: Option<T>
    ) -> SettingVecStringData where {
        let default_chain = match system_default {
            Some(value) => vec![DefaultChainLinkData::from_system_default(value)],
            None => Vec::new()
        };

        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting
            .values_with_line_numbers()
            .into_iter()
            .map(|(line_number, value)| ValidVecStringData::from_valid(line_number, value))
            .collect::<Vec<_>>();

        SettingVecStringData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(default_chain))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }

    pub fn without_default_chain<S: Scoping, T: ToEditorVecString>(
        id: Id,
        setting: &Setting<S, T>
    ) -> SettingVecStringData where {
        let invalid = setting.invalid
            .iter()
            .map(|invalid| InvalidOptionData::from_invalid(invalid, setting))
            .collect::<Vec<_>>();

        let valid = setting
            .values_with_line_numbers()
            .into_iter()
            .map(|(line_number, value)| ValidVecStringData::from_valid(line_number, value))
            .collect::<Vec<_>>();

        SettingVecStringData {
            default_chain: ModelRc::from(Rc::new(VecModel::from(Vec::new()))),
            id,
            invalid: ModelRc::from(Rc::new(VecModel::from(invalid))),
            valid: ModelRc::from(Rc::new(VecModel::from(valid)))
        }
    }
}

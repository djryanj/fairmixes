// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use faircamp_core::{
    DefaultChainLink,
    MultiDefaultChainLink
};

use crate::{
    OriginData,
    DefaultChainLinkData,
    MultiDefaultChainLinkData,
    ToFormString
};

impl DefaultChainLinkData {
    pub fn from_system_default<T: ToFormString>(
        value: T
    ) -> DefaultChainLinkData {
        let origin = OriginData::from_system_default();
        let value = value.to_form_string();

        DefaultChainLinkData {
            origin,
            value
        }
    }

    pub fn from_tag<T: ToFormString>(
        value: &T
    ) -> DefaultChainLinkData {
        let origin = OriginData::from_tag();
        let value = value.to_form_string();

        DefaultChainLinkData {
            origin,
            value
        }
    }
}

impl<T: ToFormString> From<&DefaultChainLink<T>> for DefaultChainLinkData {
    fn from(
        default_chain_link: &DefaultChainLink<T>
    ) -> DefaultChainLinkData {
        let origin = OriginData::from(&default_chain_link.origin);
        let value = default_chain_link.value.to_form_string();

        DefaultChainLinkData {
            origin,
            value
        }
    }
}

impl<T: ToFormString> From<&MultiDefaultChainLink<T>> for MultiDefaultChainLinkData {
    fn from(
        default_chain_link: &MultiDefaultChainLink<T>
    ) -> MultiDefaultChainLinkData {
        let origin = OriginData::from(&default_chain_link.origin);
        let values = default_chain_link.values
            .iter()
            .map(|value| value.to_form_string())
            .collect::<Vec<_>>();

        MultiDefaultChainLinkData {
            origin,
            values: ModelRc::from(Rc::new(VecModel::from(values)))
        }
    }
}

// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use faircamp_core::DefaultChainLink;

use crate::{
    OriginData,
    DefaultChainLinkData,
    ToEditor
};

impl DefaultChainLinkData {
    pub fn from_system_default<T: ToEditor>(
        value: T
    ) -> DefaultChainLinkData {
        let origin = OriginData::from_system_default();
        let value = value.to_editor();

        DefaultChainLinkData {
            origin,
            value
        }
    }

    pub fn from_tag<T: ToEditor>(
        value: &T
    ) -> DefaultChainLinkData {
        let origin = OriginData::from_tag();
        let value = value.to_editor();

        DefaultChainLinkData {
            origin,
            value
        }
    }
}

impl<T: ToEditor> From<&DefaultChainLink<T>> for DefaultChainLinkData {
    fn from(
        default_chain_link: &DefaultChainLink<T>
    ) -> DefaultChainLinkData {
        let origin = OriginData::from(&default_chain_link.origin);
        let value = default_chain_link.value.to_editor();

        DefaultChainLinkData {
            origin,
            value
        }
    }
}

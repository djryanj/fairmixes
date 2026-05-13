// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::DefaultChainLink;

use crate::{
    DefaultChainLinkData,
    OriginData,
    OriginScope,
    ToEditor
};

impl DefaultChainLinkData {
    pub fn from_system_default<T: ToEditor>(
        value: T
    ) -> DefaultChainLinkData {
        let origin = OriginData::from_system_default();
        let origin_scope = OriginScope::NotApplicable;
        let value = value.to_editor();

        DefaultChainLinkData {
            origin,
            origin_scope,
            value
        }
    }

    pub fn from_tag<T: ToEditor>(
        value: &T
    ) -> DefaultChainLinkData {
        let origin = OriginData::from_tag();
        let origin_scope = OriginScope::NotApplicable;
        let value = value.to_editor();

        DefaultChainLinkData {
            origin,
            origin_scope,
            value
        }
    }
}

impl<T: ToEditor> From<&DefaultChainLink<T>> for DefaultChainLinkData {
    fn from(
        default_chain_link: &DefaultChainLink<T>
    ) -> DefaultChainLinkData {
        let origin = OriginData::from(&default_chain_link.origin);
        let origin_scope = OriginScope::from(&default_chain_link.origin_scope);
        let value = default_chain_link.value.to_editor();

        DefaultChainLinkData {
            origin,
            origin_scope,
            value
        }
    }
}

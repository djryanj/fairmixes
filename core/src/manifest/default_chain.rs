// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    Origin,
    Scope,
    Scoping,
    Setting
};

#[derive(Clone, Debug)]
pub struct DefaultChain<T> {
    pub chain: Vec<DefaultChainLink<T>>
}

#[derive(Clone, Debug)]
pub struct DefaultChainLink<T> {
    pub origin: Origin,
    pub origin_scope: Scope,
    pub value: T
}

impl<T> DefaultChain<T> {
    pub fn closest(&self) -> Option<&T> {
        self.chain
            .last()
            .map(|default_chain_link| &default_chain_link.value)
    }

    pub fn from(default_chain_link: DefaultChainLink<T>) -> DefaultChain<T> {
        DefaultChain {
            chain: vec![default_chain_link]
        }
    }

    pub fn new() -> DefaultChain<T> {
        DefaultChain {
            chain: Vec::new()
        }
    }
}

impl<T: Clone> DefaultChain<T> {
    pub fn merge<S: Scoping>(
        &self,
        setting: &Setting<S, T>,
        origin: &Origin
    ) -> DefaultChain<T> {
        let mut chain = self.chain.clone();

        if let Some(value) = setting.last_value_cloned() {
            let default_chain_link = DefaultChainLink {
                origin: origin.clone(),
                origin_scope: setting.scope,
                value: value
            };

            chain.push(default_chain_link);
        }

        DefaultChain {
            chain
        }
    }

    pub fn push<S: Scoping>(
        &mut self,
        default: &Setting<S, T>,
        origin: &Origin
    ) {
        if let Some(value) = default.last_value_cloned() {
            let default_chain_link = DefaultChainLink {
                origin: origin.clone(),
                origin_scope: default.scope,
                value: value
            };

            self.chain.push(default_chain_link);
        }
    }
}

// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    Origin,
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
    pub value: T
}

#[derive(Clone, Debug)]
pub struct MultiDefaultChain<T> {
    pub chain: Vec<MultiDefaultChainLink<T>>
}

#[derive(Clone, Debug)]
pub struct MultiDefaultChainLink<T> {
    pub origin: Origin,
    pub values: Vec<T>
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

    pub fn empty() -> DefaultChain<T> {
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
                value: value
            };

            chain.push(default_chain_link);
        }

        DefaultChain {
            chain
        }
    }
}

impl<T> MultiDefaultChain<T> {
    pub fn from(multi_default_chain_link: MultiDefaultChainLink<T>) -> MultiDefaultChain<T> {
        MultiDefaultChain {
            chain: vec![multi_default_chain_link]
        }
    }

    pub fn empty() -> MultiDefaultChain<T> {
        MultiDefaultChain {
            chain: Vec::new()
        }
    }
}

impl<T: Clone> MultiDefaultChain<T> {
    pub fn closest(&self) -> Vec<T> {
        self.chain
            .last()
            .map(|multi_default_chain_link| {
                multi_default_chain_link.values.clone()
            })
            .unwrap_or(Vec::new())
    }

    pub fn merge<S: Scoping>(
        &self,
        setting: &Setting<S, T>,
        origin: &Origin
    ) -> MultiDefaultChain<T> {
        let mut chain = self.chain.clone();

        let values = setting.values_cloned();

        if !values.is_empty() {
            let multi_default_chain_link = MultiDefaultChainLink {
                origin: origin.clone(),
                values
            };

            chain.push(multi_default_chain_link);
        }

        MultiDefaultChain {
            chain
        }
    }
}

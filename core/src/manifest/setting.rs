// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::Mutex;

use enolib::RootElement;

use crate::{
    Cache,
    Context,
    Origin,
    Scope
};
use super::{
    DefaultChain,
    DefaultChainLink,
    DerivedScope,
    Emitter,
    FromManifest,
    FromManifestExtended,
    InvalidOptionError,
    MultiDefaultChain,
    MultiDefaultChainLink,
    ToManifest
};

pub trait InvalidTypeTrait {
    fn content(&self) -> &str;
    fn error(&self) -> &InvalidOptionError;
    fn explicit_scope(&self) -> bool;
}

#[derive(Clone, Debug)]
pub struct MaybeScopedInvalid {
    pub content: String,
    pub error: InvalidOptionError,
    pub explicit_scope: bool,
    /// Invalid options can only be supplied by the user in the manifest,
    /// hence there is always a line range
    pub line_range: RangeInclusive<u32>
}

#[derive(Clone, Debug)]
pub struct MaybeScopedSetting;

#[derive(Clone, Debug)]
pub struct MaybeScoped<T> {
    explicit_scope: bool,
    /// Valid options can be provided by the manifest or set through the
    /// graphical interface, hence there isn't always a line range
    /// available
    line_range: Option<RangeInclusive<u32>>,
    value: T
}

#[derive(Clone, Debug)]
pub struct ScopedInvalid {
    pub content: String,
    pub error: InvalidOptionError,
    /// Invalid options can only be supplied by the user in the manifest,
    /// hence there is always a line range
    pub line_range: RangeInclusive<u32>
}

#[derive(Clone, Debug)]
pub struct Scoped<T> {
    /// Valid options can be provided by the manifest or set through the
    /// graphical interface, hence there isn't always a line range
    /// available
    line_range: Option<RangeInclusive<u32>>,
    value: T
}

#[derive(Clone, Debug)]
pub struct ScopedSetting;

// Survival kit for generic associated types used here e.g.:
// https://leapcell.medium.com/rusts-generic-associated-types-what-is-it-a3ee6ad23f46
pub trait Scoping {
    type InvalidType: InvalidTypeTrait;
    type ValidType<T>: ValidTypeTrait<T>;
}

#[derive(Clone, Debug)]
pub struct Setting<S: Scoping, T> {
    pub invalid: Vec<S::InvalidType>,
    pub key: &'static str,
    pub scope: Scope,
    pub valid: Vec<S::ValidType<T>>
}

pub trait ValidTypeTrait<T> {
    fn line_range(&self) -> Option<RangeInclusive<u32>>;
    fn new(value: T) -> Self;
    fn set(&mut self, value: T);
    fn value(&self) -> &T;
}

impl InvalidTypeTrait for MaybeScopedInvalid {
    fn content(&self) -> &str {
        &self.content
    }

    fn error(&self) -> &InvalidOptionError {
        &self.error
    }

    fn explicit_scope(&self) -> bool {
        self.explicit_scope
    }
}

impl InvalidTypeTrait for ScopedInvalid {
    fn content(&self) -> &str {
        &self.content
    }

    fn error(&self) -> &InvalidOptionError {
        &self.error
    }

    fn explicit_scope(&self) -> bool {
        true
    }
}

impl<T> ValidTypeTrait<T> for MaybeScoped<T> {
    fn line_range(&self) -> Option<RangeInclusive<u32>> {
        self.line_range.clone()
    }

    fn new(value: T) -> MaybeScoped<T> {
        MaybeScoped {
            explicit_scope: true,
            line_range: None,
            value
        }
    }

    fn set(&mut self, value: T) {
        self.value = value;
    }

    fn value(&self) -> &T {
        &self.value
    }
}

impl<T> ValidTypeTrait<T> for Scoped<T> {
    fn line_range(&self) -> Option<RangeInclusive<u32>> {
        self.line_range.clone()
    }

    fn new(value: T) -> Scoped<T> {
        Scoped {
            line_range: None,
            value
        }
    }

    fn set(&mut self, value: T) {
        self.value = value;
    }

    fn value(&self) -> &T {
        &self.value
    }
}

impl Scoping for ScopedSetting {
    type InvalidType = ScopedInvalid;
    type ValidType<T> = Scoped<T>;
}

impl Scoping for MaybeScopedSetting {
    type InvalidType = MaybeScopedInvalid;
    type ValidType<T> = MaybeScoped<T>;
}

impl<S: Scoping, T> Setting<S, T> {
    pub fn collect_errors(&self, errors: &mut Vec<String>) {
        for invalid in &self.invalid {
            let scope = DerivedScope::new(
                invalid.explicit_scope(),
                self.scope
            );

            errors.push(invalid.error().render(self.key, &scope));
        }
    }

    pub fn count_errors(&self, count: &mut usize) {
        *count += self.invalid.len();
    }

    pub fn is_set(&self) -> bool {
        !self.valid.is_empty()
    }

    pub fn new(
        key: &'static str,
        scope: Scope
    ) -> Setting<S, T> {
        Setting {
            invalid: Vec::new(),
            key,
            scope,
            valid: Vec::new()
        }
    }

    pub fn set(
        &mut self,
        index: i32,
        value: T
    ) {
        if index >= 0 {
            if self.valid.is_empty() {
                self.valid.push(S::ValidType::new(value));
            } else {
                self.valid[index as usize].set(value);
            }
        } else {
            unimplemented!()
        }
    }

    pub fn unset(
        &mut self,
        index: i32
    ) {
        if index >= 0 {
            self.valid.remove(index as usize);
        } else {
            let invalid_index = index.abs() - 1;
            self.invalid.remove(invalid_index as usize);
        }
    }

    pub fn value(&self) -> Option<&T> {
        self.valid
            .last()
            .map(|valid| valid.value())
    }

    pub fn values(&self) -> Vec<&T> {
        self.valid
            .iter()
            .map(|valid| valid.value())
            .collect::<Vec<_>>()
    }

    pub fn values_with_line_numbers(&self) -> Vec<(Option<u32>, &T)> {
        self.valid
            .iter()
            .map(|valid| {
                let line_number = valid.line_range().map(|line_range| *line_range.start());

                (line_number, valid.value())
            })
            .collect::<Vec<_>>()
    }
}

// impl<T> Setting<MaybeScopedSetting, T> {
//     pub fn collect_errors(
//         &self,
//         errors: &mut Vec<String>,
//         key: &str
//     ) {
//         for invalid in &self.invalid {
//             let scope = match invalid.explicit_scope {
//                 true => DerivedScope::explicit(self.scope),
//                 false => DerivedScope::implicit(self.scope)
//             };

//             errors.push(invalid.error().render(key, &scope));
//         }
//     }


// }

// impl<T> Setting<ScopedSetting, T> {
//     pub fn collect_errors(
//         &self,
//         errors: &mut Vec<String>,
//         key: &str
//     ) {
//         for invalid in &self.invalid {
//             let scope = DerivedScope::explicit(self.scope);
//             errors.push(invalid.error().render(key, &scope));
//         }
//     }
// }

impl<S: Scoping, T: Clone> Setting<S, T> {
    pub fn last_value_cloned(&self) -> Option<T> {
        self.valid
            .last()
            .map(|valid| valid.value().clone())
    }

    pub fn multi_propagate(&self, origin: &Origin) -> MultiDefaultChain<T> {
        let values = self.values_cloned();

        if values.is_empty() {
            MultiDefaultChain::empty()
        } else {
            let multi_default_chain_link = MultiDefaultChainLink {
                origin: origin.clone(),
                values
            };

            MultiDefaultChain::from(multi_default_chain_link)
        }
    }

    pub fn propagate(&self, origin: &Origin) -> DefaultChain<T> {
        if let Some(value) = self.last_value_cloned() {
            let default_chain_link = DefaultChainLink {
                origin: origin.clone(),
                value
            };

            DefaultChain::from(default_chain_link)
        } else {
            DefaultChain::empty()
        }
    }

    pub fn values_cloned(&self) -> Vec<T> {
        self.valid
            .iter()
            .map(|valid| valid.value().clone())
            .collect::<Vec<_>>()
    }
}

impl<T: FromManifest> Setting<MaybeScopedSetting, T> {
    pub fn from_manifest(
        &mut self,
        element: &dyn RootElement,
        explicit_scope: bool
    ) {
        let line_range = element.line_range();
        let result = T::from_manifest(element);

        match result {
            Ok(value) => {
                let valid = MaybeScoped {
                    explicit_scope,
                    line_range: Some(line_range),
                    value
                };

                self.valid.push(valid);
            }
            Err(error) => {
                let content = element.snippet_with_options(&enolib::TextPrinter, false);

                let invalid = MaybeScopedInvalid {
                    content,
                    error,
                    explicit_scope,
                    line_range
                };

                self.invalid.push(invalid);
            }
        }
    }
}

impl<T: FromManifest> Setting<ScopedSetting, T> {
    pub fn from_manifest(
        &mut self,
        element: &dyn RootElement,
    ) {
        let line_range = element.line_range();
        let result = T::from_manifest(element);

        match result {
            Ok(value) => {
                let valid = Scoped {
                    line_range: Some(line_range),
                    value
                };

                self.valid.push(valid);
            }
            Err(error) => {
                let content = element.snippet_with_options(&enolib::TextPrinter, false);

                let invalid = ScopedInvalid {
                    content,
                    error,
                    line_range
                };

                self.invalid.push(invalid);
            }
        }
    }
}

impl<T: FromManifestExtended> Setting<MaybeScopedSetting, T> {
    pub fn from_manifest_extended(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &dyn RootElement,
        explicit_scope: bool
    ) {
        let line_range = element.line_range();
        let result = T::from_manifest_extended(
            cache,
            context,
            dir,
            element
        );

        match result {
            Ok(value) => {
                let valid = MaybeScoped {
                    explicit_scope,
                    line_range: Some(line_range),
                    value
                };

                self.valid.push(valid);
            }
            Err(error) => {
                let content = element.snippet_with_options(&enolib::TextPrinter, false);

                let invalid = MaybeScopedInvalid {
                    content,
                    error,
                    explicit_scope,
                    line_range
                };

                self.invalid.push(invalid);
            }
        }
    }
}

impl<T: FromManifestExtended> Setting<ScopedSetting, T> {
    pub fn from_manifest_extended(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &dyn RootElement,
    ) {
        let line_range = element.line_range();
        let result = T::from_manifest_extended(
            cache,
            context,
            dir,
            element
        );

        match result {
            Ok(value) => {
                let valid = Scoped {
                    line_range: Some(line_range),
                    value
                };

                self.valid.push(valid);
            }
            Err(error) => {
                let content = element.snippet_with_options(&enolib::TextPrinter, false);

                let invalid = ScopedInvalid {
                    content,
                    error,
                    line_range
                };

                self.invalid.push(invalid);
            }
        }
    }
}

impl<T: ToManifest> Setting<MaybeScopedSetting, T> {
    pub fn emit(&self, emitter: &mut Emitter) {
        for invalid in &self.invalid {
            emitter.register(&invalid.content, Some(invalid.line_range.clone()));
        }

        for valid in &self.valid {
            let scope_prefix = self.scope.prefix(valid.explicit_scope);
            let content = valid.value.to_manifest(self.key, scope_prefix);

            emitter.register(content, valid.line_range.clone());
        }
    }
}

impl<T: ToManifest> Setting<ScopedSetting, T> {
    pub fn emit(&self, emitter: &mut Emitter) {
        for invalid in &self.invalid {
            emitter.register(&invalid.content, Some(invalid.line_range.clone()));
        }

        for valid in &self.valid {
            let scope_prefix = self.scope.prefix(true);
            let content = valid.value.to_manifest(self.key, scope_prefix);

            emitter.register(content, valid.line_range.clone());
        }
    }
}

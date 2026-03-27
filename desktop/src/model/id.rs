// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::SharedString;

use faircamp_core::SourcePath;

use crate::{
    ContextId,
    Id,
    ObjectId,
    SettingId
};

pub struct IdBuilder {
    object_id: ObjectId,
    source_path: SharedString
}

pub struct IdBuilderWithContext<'a> {
    context_id: ContextId,
    id_builder: &'a IdBuilder
}

impl Id {
    /// Convenience function to get the SourcePath in the native type
    pub fn source_path(&self) -> SourcePath {
        SourcePath::new(self.source_path.to_string())
    }
}

impl IdBuilder {
    pub fn new(
        object_id: ObjectId,
        source_path: SharedString
    ) -> IdBuilder {
        IdBuilder {
            object_id,
            source_path
        }
    }

    pub fn with_context<'a>(
        &'a self,
        context_id: ContextId
    ) -> IdBuilderWithContext<'a> {
        IdBuilderWithContext::new(context_id, self)
    }
}

impl<'a> IdBuilderWithContext<'a> {
    pub fn for_setting(&self, setting_id: SettingId) -> Id {
        Id {
            context_id: self.context_id,
            object_id: self.id_builder.object_id,
            setting_id,
            source_path: self.id_builder.source_path.clone()
        }
    }

    pub fn new(
        context_id: ContextId,
        id_builder: &'a IdBuilder,
    ) -> IdBuilderWithContext<'a> {
        IdBuilderWithContext {
            context_id,
            id_builder
        }
    }
}

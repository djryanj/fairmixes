// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ops::{Deref, RangeInclusive};
use std::path::Path;

use enolib::Element;
use indoc::formatdoc;

use faircamp_util::ffs;

use crate::{
    DerivedScope,
    DownloadFormat,
    Error,
    SiteCheck,
    SourcePath
};

mod default_chain;
mod emitter;
mod from_manifest;
mod from_manifest_extended;
mod setting;
mod to_manifest;

pub use default_chain::{DefaultChain, DefaultChainLink};
pub use emitter::{Emit, Emitter};
pub use from_manifest::FromManifest;
pub use from_manifest_extended::FromManifestExtended;
pub use setting::{
    InvalidTypeTrait,
    MaybeScoped,
    MaybeScopedInvalid,
    MaybeScopedSetting,
    ScopedSetting,
    Scoping,
    Setting
};
pub use to_manifest::ToManifest;

#[derive(Clone, Debug)]
pub struct Comment {
    pub line: String,
    pub line_number: u32
}

#[derive(Clone, Debug)]
pub enum CustomMessageData {
    DoubleString((String, String)),
    None,
    String(String),
    Usize(usize),
}

#[derive(Clone, Debug)]
pub struct DownloadCodes(pub Vec<String>);

#[derive(Clone, Debug)]
pub enum DownloadFormats {
    Custom(Vec<DownloadFormat>),
    None
}

#[derive(Clone, Copy, Debug)]
pub enum EnabledBool {
    Disabled,
    Enabled
}

pub trait ErrorCollector {
    fn check(&self, site_check: &mut SiteCheck, source_path: &SourcePath);
    fn count_errors(&self, count: &mut usize);
}

/// This is a marker/unit type we use for flags in the manifests, that is,
/// settings that have no differentiated value asides their absence/presence.
/// For instance the option "offline" in a manifest provides information
/// solely through being present/absent.
#[derive(Clone, Debug)]
pub struct Flag;

#[derive(Clone, Debug)]
pub enum ImageDescription {
    Embed(String),
    Field(String)
}

#[derive(Clone, Debug)]
pub enum InvalidOptionError {
    BadValue {
        allowed_values: &'static [&'static str]
    },
    CustomMessage {
        data: CustomMessageData,
        message: fn(&CustomMessageData, &str, &DerivedScope) -> String
    },
    NoEmbed {
        // A closure that generates (an) example(s) when passed key and scope
        examples: fn(&str, &DerivedScope) -> String
    },
    NoFlag,
    NoFieldWithAttributes {
        // A closure that generates (an) example(s) when passed key and scope
        examples: fn(&str, &DerivedScope) -> String
    },
    NoFieldWithItems {
        // A closure that generates (an) example(s) when passed key and scope
        examples: fn(&str, &DerivedScope) -> String
    },
    NoFieldWithValue {
        // A closure that generates (an) example(s) when passed key and scope
        examples: fn(&str, &DerivedScope) -> String
    }
}

#[derive(Clone, Debug)]
pub struct Manifest<S> {
    pub comments: Vec<Comment>,
    pub content: String,
    pub settings: S,
    pub syntax_error: Option<SyntaxError>,
    pub unrecognized_settings: Vec<UnrecognizedSetting>
}

#[derive(Clone, Debug)]
pub struct MultilineString {
    pub content: String
}

/// Type-wise just a string, but constrained by the maximum length for a synopsis
#[derive(Clone, Debug)]
pub struct Synopsis {
    pub content: String
}

#[derive(Clone, Debug)]
pub struct SyntaxError {
    pub line_number: u32,
    pub message: String
}

#[derive(Clone, Debug)]
pub struct UnrecognizedSetting {
    pub content: String,
    pub error: UnrecognizedSettingError,
    pub key: String,
    pub line_range: RangeInclusive<u32>,
    pub scope: DerivedScope
}

#[derive(Clone, Debug)]
pub enum UnrecognizedSettingError {
    BadKey {
        allowed_keys: &'static [&'static str]
    },
    BadScope {
        allowed_scopes: Vec<DerivedScope>
    }
}

#[derive(Clone, Copy, Debug)]
pub enum YesBool {
    No,
    Yes
}

impl Comment {
    pub fn new(line: String, line_number: u32) -> Comment {
        Comment {
            line,
            line_number
        }
    }
}

impl CustomMessageData {
    pub fn double_string(&self) -> &(String, String) {
        if let CustomMessageData::DoubleString(double_string_tuple) = self {
            double_string_tuple
        } else {
            panic!("Double String requested from CustomMessageData, but it was not stored with that type");
        }
    }

    pub fn string(&self) -> &str {
        if let CustomMessageData::String(string) = self {
            string
        } else {
            panic!("String requested from CustomMessageData, but it was not stored with that type");
        }
    }

    pub fn usize(&self) -> usize {
        if let CustomMessageData::Usize(number) = self {
            *number
        } else {
            panic!("usize requested from CustomMessageData, but it was not stored with that type");
        }
    }
}

impl Into<bool> for &EnabledBool {
    fn into(self) -> bool {
        match self {
            EnabledBool::Disabled => false,
            EnabledBool::Enabled => true
        }
    }
}

impl TryFrom<&str> for EnabledBool {
    type Error = &'static [&'static str];

    fn try_from(key: &str) -> Result<EnabledBool, &'static [&'static str]> {
        match key {
            "disabled" => Ok(EnabledBool::Disabled),
            "enabled" => Ok(EnabledBool::Enabled),
            _ => Err(&["disabled", "enabled"])
        }
    }
}

impl DownloadCodes {
    // Make sure the input is validated for allowed/prohibited characters
    pub fn from_multiline_unchecked(string: &str) -> DownloadCodes {
        let values = string
            .lines()
            .filter_map(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    None
                } else {
                    Some(line_trimmed.to_string())
                }
            })
            .collect::<Vec<_>>();

        DownloadCodes(values)
    }

    // The characters A-Za-z0-9_- are allowed
    pub fn validate_single(value: &str) -> bool {
        value
            .chars()
            .all(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    }
}

impl Deref for DownloadCodes {
    type Target = Vec<String>;

    fn deref(&self) -> &Vec<String> {
        &self.0
    }
}

impl DownloadFormats {
    pub fn as_slice(&self) -> &[DownloadFormat] {
        match self {
            DownloadFormats::Custom(download_formats) => download_formats.as_slice(),
            DownloadFormats::None => &[]
        }
    }
}

impl From<Vec<DownloadFormat>> for DownloadFormats {
    fn from(download_formats: Vec<DownloadFormat>) -> DownloadFormats {
        DownloadFormats::Custom(download_formats)
    }
}

impl TryFrom<&str> for DownloadFormats {
    type Error = &'static [&'static str];

    fn try_from(key: &str) -> Result<DownloadFormats, &'static [&'static str]> {
        match key {
            "none" => Ok(DownloadFormats::None),
            _ => Err(&["none"])
        }
    }
}

impl ImageDescription {
    pub fn content(&self) -> &String {
        match self {
            ImageDescription::Embed(content) => content,
            ImageDescription::Field(content) => content
        }
    }

    pub fn derive_type(
        content: impl Into<String>
    ) -> ImageDescription {
        let content = content.into();

        if content.lines().count() > 1 {
            ImageDescription::Embed(content)
        } else {
            ImageDescription::Field(content)
        }
    }
}

impl Deref for ImageDescription {
    type Target = str;

    fn deref(&self) -> &str {
        match self {
            ImageDescription::Embed(content) => content,
            ImageDescription::Field(content) => content
        }
    }
}

impl InvalidOptionError {
    // TODO: PoC passing and using language/translations here (sometime, not first priority)
    pub fn render(&self, key: &str, scope: &DerivedScope) -> String {
        // TODO: Further flesh out message generation, just roughly prototyped so far
        match self {
            InvalidOptionError::BadValue { allowed_values } => {
                let allowed_values = allowed_values.join(", ");
                format!("Bad value, allowed are {allowed_values}")
            }
            InvalidOptionError::CustomMessage { data, message } => {
                message(data, key, scope)
            }
            InvalidOptionError::NoEmbed { examples } => {
                examples(key, scope)
            }
            InvalidOptionError::NoFlag => {
                format!("Should be a flag")
            }
            InvalidOptionError::NoFieldWithAttributes { examples } => {
                examples(key, scope)
            }
            InvalidOptionError::NoFieldWithItems { examples } => {
                examples(key, scope)
            }
            InvalidOptionError::NoFieldWithValue { examples } => {
                examples(key, scope)
            }
        }
    }
}

impl<S> Manifest<S> {
    fn emit_comments(&self, emitter: &mut Emitter) {
        for comment in &self.comments {
            let line = comment.line.clone();
            let line_number = comment.line_number;

            emitter.register(line, Some(line_number..=line_number));
        }
    }

    fn emit_unrecognized_settings(&self, emitter: &mut Emitter) {
        for unrecognized_setting in &self.unrecognized_settings {
            let line = unrecognized_setting.content.clone();
            let line_range = unrecognized_setting.line_range.clone();

            emitter.register(line, Some(line_range));
        }
    }

    fn emit_altered_unrecognized_settings(
        &self,
        content: &str,
        emitter: &mut Emitter,
        index: usize
    ) {
        for (iter_index, unrecognized_setting) in self.unrecognized_settings.iter().enumerate() {
            let line = if iter_index == index {
                content.to_string()
            } else {
                unrecognized_setting.content.clone()
            };

            // TODO: line_range is dynamic here but we don't factor that in
            // yet. Evaluate implications and how we can improve it.
            let line_range = unrecognized_setting.line_range.clone();

            emitter.register(line, Some(line_range));
        }
    }

    // TODO: There is a somewhat obvious design issue (not critical but
    // something we should look into and improve) around how we always
    // initialize a manifest for artist/catalog/..., even if there is no
    // manifest at all present (!). It should probably be wrapped in an
    // Option, or be an enum (the latter might be simpler for handling
    // because we don't have to account for Some/None everywhere but let the
    // enum itself delegate to its optional content through its interface)
    pub fn new(settings: S) -> Manifest<S> {
        Manifest {
            comments: Vec::new(),
            content: String::new(),
            settings,
            syntax_error: None,
            unrecognized_settings: Vec::new()
        }
    }

    pub fn read(
        &mut self,
        content: String
    ) -> Result<enolib::Document, ()> {
        self.content = content;

        match enolib::parse_with_printer(&self.content, platform_printer()) {
            Ok(document) => {
                self.register_comments(&document);

                Ok(document)
            }
            Err(err) => {
                let syntax_error = SyntaxError {
                    line_number: err.line,
                    message: err.message
                };

                self.syntax_error = Some(syntax_error);

                Err(())
            }
        }
    }

    pub fn register_comments(&mut self, document: &enolib::Document) {
        for comment in document.comments() {
            let comment = Comment::new(
                comment.line().to_string(),
                comment.line_number()
            );

            self.comments.push(comment)
        }
    }

    pub fn register_unrecognized(
        &mut self,
        element: &Element,
        error: UnrecognizedSettingError,
        key: &str,
        scope: DerivedScope
    ) {
        let unrecognized_setting = UnrecognizedSetting::new(
            element,
            error,
            key,
            scope
        );

        self.unrecognized_settings.push(unrecognized_setting)
    }

    pub fn write_to_disk(
        &self,
        manifest_path: &Path
    ) -> Result<(), ffs::Error> {
        ffs::write(manifest_path, &self.content)
    }
}

impl<S: Emit> Manifest<S> {
    pub fn generate_with_altered_unrecognized_setting(
        &self,
        content: &str,
        index: usize
    ) -> String {
        let mut emitter = Emitter::new();

        self.settings.emit(&mut emitter);
        self.emit_comments(&mut emitter);
        self.emit_altered_unrecognized_settings(
            &content,
            &mut emitter,
            index
        );

        emitter.emit()
    }

    pub fn regenerate(&mut self) {
        let mut emitter = Emitter::new();

        self.settings.emit(&mut emitter);
        self.emit_comments(&mut emitter);
        self.emit_unrecognized_settings(&mut emitter);

        self.content = emitter.emit();
    }
}

impl<S: ErrorCollector> Manifest<S> {
    pub fn check(
        &self,
        site_check: &mut SiteCheck,
        source_path: &SourcePath
    ) {
        if let Some(syntax_error) = &self.syntax_error {
            let error = Error::with_line_number(
                syntax_error.line_number,
                source_path.clone(),
                &syntax_error.message
            );

            site_check.error(error);
        } else {
            for unrecognized_setting in &self.unrecognized_settings {
                let unrecognized_error = unrecognized_setting.render_error();
                let error = Error::with_line_number(
                    *unrecognized_setting.line_range.start(),
                    source_path.clone(),
                    unrecognized_error
                );

                site_check.error(error);
            }

            self.settings.check(site_check, source_path);
        }
    }

    pub fn count_errors(&self, count: &mut usize) {
        if self.syntax_error.is_some() {
            *count += 1;
        } else {
            *count += self.unrecognized_settings.len();

            self.settings.count_errors(count);
        }
    }
}

impl MultilineString {
    pub fn new(content: impl Into<String>) -> MultilineString {
        MultilineString {
            content: content.into()
        }
    }
}

impl Deref for MultilineString {
    type Target = str;

    fn deref(&self) -> &str {
        &self.content
    }
}

impl Synopsis {
    pub const MAX_CHARS: usize = 256;
}

impl TryFrom<&str> for Synopsis {
    type Error = usize;

    /// In case of failure returns the amount of characters in the string so
    /// the caller can build a localized error message using that and
    /// `Synopsis::MAX_CHARS`
    fn try_from(content: &str) -> Result<Synopsis, usize> {
        let chars_count = content.chars().count();

        if chars_count <= Synopsis::MAX_CHARS {
            let synopsis = Synopsis {
                content: content.into()
            };

            Ok(synopsis)
        } else {
            Err(chars_count)
        }
    }
}

impl UnrecognizedSetting {
    pub fn new(
        element: &Element,
        error: UnrecognizedSettingError,
        key: impl Into<String>,
        scope: DerivedScope
    ) -> UnrecognizedSetting {
        let content = element.snippet_with_options(&enolib::TextPrinter, false);
        let key = key.into();
        let line_range = element.line_range();

        UnrecognizedSetting {
            content,
            error,
            key,
            line_range,
            scope
        }
    }

    // TODO: Pass and use translations eventually
    pub fn render_error(&self) -> String {
        let scope = self.scope.to_string();

        match &self.error {
            UnrecognizedSettingError::BadKey { allowed_keys } => {
                let allowed_keys = allowed_keys.join(", ");
                let key = &self.key;

                formatdoc!("
                    The key '{key}' was not recognized (inside this context and the scope '{scope}').

                    Allowed keys in this context and scope are: {allowed_keys}

                    Also check if you are using the right scope, in case your key does not appear in the list above.
                ")
            }
            UnrecognizedSettingError::BadScope { allowed_scopes } => {
                let allowed_scopes = allowed_scopes
                    .iter()
                    .map(|scope| scope.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");

                formatdoc!("
                    This scope in not available in this manifest at all.

                    Allowed scopes in this manifest are: {allowed_scopes}
                ")
            }
        }
    }
}

impl UnrecognizedSettingError {
    pub fn bad_key(
        allowed_keys: &'static [&'static str]
    ) -> UnrecognizedSettingError {
        UnrecognizedSettingError::BadKey {
            allowed_keys
        }
    }

    pub fn bad_scope(
        allowed_scopes: Vec<DerivedScope>
    ) -> UnrecognizedSettingError {
        UnrecognizedSettingError::BadScope {
            allowed_scopes
        }
    }
}

impl Into<bool> for &YesBool {
    fn into(self) -> bool {
        match self {
            YesBool::No => false,
            YesBool::Yes => true
        }
    }
}

impl TryFrom<&str> for YesBool {
    type Error = &'static [&'static str];

    fn try_from(key: &str) -> Result<YesBool, &'static [&'static str]> {
        match key {
            "no" => Ok(YesBool::No),
            "yes" => Ok(YesBool::Yes),
            _ => Err(&["no", "yes"])
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn platform_printer() -> Box<enolib::TextPrinter> {
    // TODO: Temporarily hard-coded to text for GUI development/testing - eventually reconsider an elegant
    // dynamically switched way (maybe using generics instead of dynamic dispatch via Box<...>?)
    // Also, we probably should (will need to?) publicly expose the `Printer` trait in enolib so
    // we can more easily pull this off.
    // Box::new(enolib::TerminalPrinter)
    Box::new(enolib::TextPrinter)
}

// TODO: Replace with terminal capability based approach, this is
//       just to temporarily fix the situation in Windows command prompt.
#[cfg(target_os = "windows")]
pub fn platform_printer() -> Box<enolib::TextPrinter> {
    Box::new(enolib::TextPrinter)
}

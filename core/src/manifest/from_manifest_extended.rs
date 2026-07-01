// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::Element;
use indoc::formatdoc;

use crate::{
    Cache,
    Context,
    DerivedScope,
    ImageReference,
    SiteAsset,
    ThemePaint
};

use super::{
    CustomMessageData,
    InvalidOptionError
};

pub trait FromManifestExtended where Self: Sized {
    fn from_manifest_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &Element
    ) -> Result<Self, InvalidOptionError>;
}

impl FromManifestExtended for ImageReference {
    fn from_manifest_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &Element
    ) -> Result<ImageReference, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            let absolute_path = dir.join(value);

            if !absolute_path.exists() {
                fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                    let absolute_path = data.string();
                    format!("The referenced file {absolute_path} was not found.")
                }

                let data = CustomMessageData::String(absolute_path.display().to_string());

                return Err(InvalidOptionError::CustomMessage { data, message });
            }

            if !absolute_path.starts_with(&context.site_dir) {
                fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                    let absolute_path = data.string();
                    format!("The referenced file {absolute_path} lies outside the site directory, but only files within the site directory may be referenced.")
                }

                let data = CustomMessageData::String(absolute_path.display().to_string());

                return Err(InvalidOptionError::CustomMessage { data, message });
            }

            let user_path = value.to_string();

            // TODO: Implement a check for supported image format
            // extension(relevant const currently in fair_dir.rs
            // but we might want to generalize this somewhere
            // else)
            match true {
                true => {
                    let source_path = absolute_path
                        .strip_prefix(&context.site_dir)
                        .unwrap();

                    let obtained_image = cache
                        .lock()
                        .unwrap()
                        .get_or_create_image_view(context, source_path);

                    let image_reference = ImageReference::new(
                        obtained_image,
                        user_path
                    );

                    return Ok(image_reference);
                }
                false => {
                    // fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                    //     data.string().to_string()
                    // }

                    // let data = CustomMessageData::String(err.to_string());

                    // return Err(InvalidOptionError::CustomMessage { data, message });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with a value (relative path to an image file), e.g.:

                {scope}{key}: image.png
            ")
        }

        Err(InvalidOptionError::NoFieldWithAttributes { examples })
    }
}

impl FromManifestExtended for ThemePaint {
    fn from_manifest_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &Element
    ) -> Result<ThemePaint, InvalidOptionError> {
        if let Some(attributes) = element.attributes() {
            let mut theme_paint = ThemePaint::new();

            for attribute in attributes {
                match attribute.key() {
                    "accent_brightening" => {
                        if let Some(value) = attribute.value() {
                            match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                Some(percentage) => theme_paint.accent_brightening = Some(percentage),
                                None => {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let value = data.string();

                                        format!(r"Unsupported value '{value}' for 'accent_brightening' (accepts a percentage in the range 0-100 - without the % sign)")
                                    }

                                    let data = CustomMessageData::String(value.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            }
                        }
                    }
                    "accent_chroma" => {
                        if let Some(value) = attribute.value() {
                            match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                Some(percentage) => theme_paint.accent_chroma = Some(percentage),
                                None => {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let value = data.string();

                                        format!(r"Unsupported value '{value}' for 'accent_chroma' (accepts a percentage in the range 0-100 - without the % sign)")
                                    }

                                    let data = CustomMessageData::String(value.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            }
                        }
                    }
                    "accent_hue" => {
                        if let Some(value) = attribute.value() {
                            match value.parse::<u16>().ok().filter(|degrees| *degrees <= 360) {
                                Some(degrees) => theme_paint.accent_hue = Some(degrees),
                                None => {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let value = data.string();

                                        format!(r"Unsupported value '{value}' for 'accent_hue' (accepts an amount of degrees in the range 0-360)")
                                    }

                                    let data = CustomMessageData::String(value.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            }
                        }
                    }
                    "background_alpha" => {
                        if let Some(value) = attribute.value() {
                            match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                Some(percentage) => theme_paint.background_alpha = Some(percentage),
                                None => {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let value = data.string();

                                        format!(r"Unsupported value '{value}' for 'background_alpha' (accepts a percentage in the range 0-100 - without the % sign)")
                                    }

                                    let data = CustomMessageData::String(value.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            }
                        }
                    }
                    // TODO: Check if the path lies within the site directory, reject if it doesn't
                    "background_image" => {
                        if let Some(value) = attribute.value() {
                            let absolute_path = dir.join(&value);

                            if !absolute_path.exists() {
                                fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                    let absolute_path = data.string();
                                    format!("The referenced file {absolute_path} was not found.")
                                }

                                let data = CustomMessageData::String(absolute_path.display().to_string());

                                return Err(InvalidOptionError::CustomMessage { data, message });
                            }

                            if !absolute_path.starts_with(&context.site_dir) {
                                fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                    let absolute_path = data.string();
                                    format!("The referenced file {absolute_path} lies outside the site directory, but only files within the site directory may be referenced.")
                                }

                                let data = CustomMessageData::String(absolute_path.display().to_string());

                                return Err(InvalidOptionError::CustomMessage { data, message });
                            }

                            let user_path = value.to_string();

                            let source_path = absolute_path
                                .strip_prefix(&context.site_dir)
                                .unwrap();

                            let obtained_image = cache
                                .lock()
                                .unwrap()
                                .get_or_create_image_view(context, source_path);

                            let image_reference = ImageReference::new(
                                obtained_image,
                                user_path
                            );

                            theme_paint.background_image = Some(image_reference);
                        }
                    }
                    "base_chroma" => {
                        if let Some(value) = attribute.value() {
                            match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                Some(percentage) => theme_paint.base_chroma = Some(percentage),
                                None => {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let value = data.string();

                                        format!(r"Unsupported value '{value}' for 'base_chroma' (accepts a percentage in the range 0-100 - without the % sign)")
                                    }

                                    let data = CustomMessageData::String(value.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            }
                        }
                    }
                    "base_hue" => {
                        if let Some(value) = attribute.value() {
                            match value.parse::<u16>().ok().filter(|degrees| *degrees <= 360) {
                                Some(degrees) => theme_paint.base_hue = Some(degrees),
                                None => {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let value = data.string();

                                        format!(r"Unsupported value '{value}' for 'base_hue' (accepts an amount of degrees in the range 0-360)")
                                    }

                                    let data = CustomMessageData::String(value.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            }
                        }
                    }
                    "dynamic_range" => {
                        if let Some(value) = attribute.value() {
                            match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                Some(percentage) => theme_paint.dynamic_range = Some(percentage),
                                None => {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let value = data.string();

                                        format!(r"Unsupported value '{value}' for 'dynamic_range' (accepts a percentage in the range 0-100 - without the % sign)")
                                    }

                                    let data = CustomMessageData::String(value.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            }
                        }
                    }
                    _ => {
                        // TODO: BadAttribute variant?
                        return Err(InvalidOptionError::BadValue {
                            allowed_values: &[
                                "accent_brightening",
                                "accent_chroma",
                                "accent_hue",
                                "background_alpha",
                                "background_image",
                                "base_chroma",
                                "base_hue",
                                "dynamic_range"
                            ]
                        });
                    }
                }
            }

            return Ok(theme_paint);
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with attributes, e.g.:

                {scope}{key}:
                base_chroma = 20
                base_hue = 90
                dynamic_range = 40
            ")
        }

        Err(InvalidOptionError::NoFieldWithAttributes { examples })
    }
}

impl FromManifestExtended for Vec<SiteAsset> {
    fn from_manifest_extended(
        _cache: &Mutex<Cache>,
        _context: &Context,
        dir: &Path,
        element: &Element
    ) -> Result<Vec<SiteAsset>, InvalidOptionError> {
        if let Some(values) = element.item_values() {
            let vec = values
                .map(|value| {
                    let absolute_path = dir.join(value);

                    if absolute_path.exists() {
                        let user_path = value.to_string();
                        let site_asset = SiteAsset::new(absolute_path, user_path);

                        Ok(site_asset)
                    } else {
                        fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                            let absolute_path = data.string();
                            format!("The referenced file {absolute_path} was not found")
                        }

                        let data = CustomMessageData::String(absolute_path.display().to_string());

                        Err(InvalidOptionError::CustomMessage { data, message })
                    }
                })
                .collect::<Result<_, _>>()?;

            return Ok(vec);
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as a field with items, for instance:

                {scope}{key}:
                - custom.css
                - custom.js
            "#)
        }

        Err(InvalidOptionError::NoFieldWithItems { examples })
    }
}

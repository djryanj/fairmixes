// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::RootElement;
use indoc::formatdoc;

use crate::{
    Cache,
    Context,
    DerivedScope,
    DescribedImage,
    Favicon,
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
        element: &dyn RootElement
    ) -> Result<Self, InvalidOptionError>;
}

impl FromManifestExtended for DescribedImage {
    fn from_manifest_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &dyn RootElement
    ) -> Result<DescribedImage, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(attributes) = field.attributes() {
                let mut path_relative_to_catalog = None;
                let mut description = None;
                let mut user_path = None;

                for attribute in attributes {
                    match attribute.key() {
                        "description" => {
                            if let Some(value) = attribute.value() {
                                description = Some(value.to_string());
                            }
                        }
                        "file" => {
                            // file is a path relative to the manifest
                            if let Some(value) = attribute.value() {
                                let absolute_path = dir.join(value);

                                if absolute_path.exists() {
                                    path_relative_to_catalog = Some(absolute_path.strip_prefix(&context.site_dir).unwrap().to_path_buf());
                                    user_path = Some(value.to_string());
                                } else {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let absolute_path = data.string();
                                        format!("The referenced file {absolute_path} was not found")
                                    }

                                    let data = CustomMessageData::String(absolute_path.display().to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }

                            }
                        }
                        _ => {
                            // TODO: BadAttribute variant?
                            // Originally this was:
                            // let message = "The key/name of this attribute was not recognized, only 'description' and 'file' are recognized inside an image field";
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["description", "file"]
                            });
                        }
                    }
                }

                if let Some(path) = path_relative_to_catalog {
                    let obtained_image = cache
                        .lock()
                        .unwrap()
                        .get_or_create_image_view(context, &path);

                    let described_image = DescribedImage::new(
                        description,
                        obtained_image,
                        user_path.unwrap()
                    );

                    return Ok(described_image);
                } else {
                    fn message(_data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                        formatdoc!(r#"
                            {scope}{key} needs to always at least specify a file, e.g.:

                            {scope}{key}:
                            file = example.jpg
                        "#)
                    }

                    let data = CustomMessageData::None;

                    return Err(InvalidOptionError::CustomMessage { data, message });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with attributes, e.g.:

                {scope}{key}:
                description = Celestial patterns
                file = example.jpg
            ")
        }

        Err(InvalidOptionError::NoFieldWithAttributes { examples })    
    }
}

impl FromManifestExtended for Favicon {
    fn from_manifest_extended(
        _cache: &Mutex<Cache>,
        _context: &Context,
        dir: &Path,
        element: &dyn RootElement
    ) -> Result<Favicon, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    if value == "none" {
                        return Ok(Favicon::None);
                    } else {
                        let absolute_path = dir.join(value);

                        if absolute_path.exists() {
                            match Favicon::custom(absolute_path) {
                                Ok(favicon) => return Ok(favicon),
                                Err(err) => {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        data.string().to_string()
                                    }

                                    let data = CustomMessageData::String(err.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            }
                        } else {
                            fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                let absolute_path = data.string();
                                format!("The referenced file {absolute_path} was not found.")
                            }

                            let data = CustomMessageData::String(absolute_path.display().to_string());

                            return Err(InvalidOptionError::CustomMessage { data, message });
                        }
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with a value (relative path to an .ico/.png file), e.g.:

                {scope}{key}: favicon.png
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifestExtended for ThemePaint {
    fn from_manifest_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &dyn RootElement
    ) -> Result<ThemePaint, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(attributes) = field.attributes() {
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
                        "background_image" => {
                            if let Some(Ok(path_relative_to_manifest)) = attribute.optional_value::<String>() {
                                let absolute_path = dir.join(&path_relative_to_manifest);

                                if absolute_path.exists() {
                                    let path_relative_to_catalog = absolute_path.strip_prefix(&context.site_dir).unwrap();
                                    let image = cache.lock().unwrap().get_or_create_image_view(context, path_relative_to_catalog);
                                    theme_paint.background_image = Some(image);
                                } else {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let path_relative_to_manifest = data.string();
                                        format!("Invalid background_image setting value '{path_relative_to_manifest}' (The referenced file was not found)")
                                    }

                                    let data = CustomMessageData::String(path_relative_to_manifest.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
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
        element: &dyn RootElement
    ) -> Result<Vec<SiteAsset>, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(items) = field.items() {
                let vec = items
                    .iter()
                    .filter_map(|item| {
                        item
                            .value()
                            .map(|value| {
                                // TODO: We need the dir (ouch) - extend trait :)
                                let absolute_path = dir.join(value);

                                if absolute_path.exists() {
                                    let site_asset = SiteAsset::new(absolute_path);
                                    Ok(site_asset)
                                } else {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let absolute_path = data.string();
                                        format!("The referenced file {absolute_path} was not found")
                                    }

                                    let data = CustomMessageData::String(absolute_path.display().to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            })
                    })
                    .collect::<Result<_, _>>()?;

                return Ok(vec);
            }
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

// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum Favicon {
    Custom {
        absolute_path: PathBuf,
        extension: String,
    },
    Default,
    None
}

impl Favicon {
    pub fn custom(absolute_path: PathBuf) -> Result<Favicon, String> {
        match absolute_path.extension() {
            Some(extension) => {
                if extension == "ico" || extension == "png" {
                    let favicon = Favicon::Custom {
                        extension: extension.to_str().unwrap().to_string(),
                        absolute_path
                    };

                    Ok(favicon)
                } else {
                    Err(format!("Favicon file extension {:?} not supported (only .ico/.png is supported)", extension))
                }
            }
            None => Err(String::from("Custom favicon file needs to have a file extension"))
        }
    }
}

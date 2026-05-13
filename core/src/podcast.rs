// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::LazyLock;

use enolib::RootElement;
use serde_derive::{Deserialize, Serialize};

use crate::{
    DefaultChain,
    Emitter,
    Error,
    MaybeScopedSetting,
    Origin,
    Scope,
    ScopedSetting,
    Setting,
    SourcePath,
    UnrecognizedOptionError,
    YesBool
};

// We expect(unused) because rustc does not factor in construction in
// LazyLock<...> context and produces a false positive warning
#[derive(Debug)]
#[expect(unused)]
pub struct ApplePodcastsCategory {
    label: &'static str,
    subcategories: Vec<&'static str>
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PodcastCategory {
    pub category: String,
    pub subcategory: Option<String>
}

#[derive(Clone, Debug)]
pub struct PodcastDefaults {
    pub categories: Setting<ScopedSetting, Vec<PodcastCategory>>,
    pub explicit: Setting<ScopedSetting, YesBool>
}

#[derive(Clone, Debug)]
pub struct PodcastDefaultChains {
    pub categories: DefaultChain<Vec<PodcastCategory>>,
    pub explicit: DefaultChain<YesBool>
}

#[derive(Clone, Debug)]
pub struct PodcastOptions {
    pub categories: Setting<MaybeScopedSetting, Vec<PodcastCategory>>,
    pub explicit: Setting<MaybeScopedSetting, YesBool>
}

impl PodcastCategory {
    pub fn new(
        category: String,
        subcategory: Option<String>
    ) -> PodcastCategory {
        PodcastCategory {
            category,
            subcategory
        }
    }
}

impl Into<String> for &PodcastCategory {
    fn into(self) -> String {
        let category = &self.category;

        if let Some(subcategory) = &self.subcategory {
            format!("{category} > {subcategory}")
        } else {
            category.to_string()
        }
    }
}

impl TryFrom<&str> for PodcastCategory {
    type Error = ();

    fn try_from(string: &str) -> Result<PodcastCategory, ()> {
        if let Some((category, subcategory)) = string.split_once('>') {
            if subcategory.contains('>') {
                Err(())
            } else {
                let category = category.trim_end().to_string();
                let subcategory = subcategory.trim_start().to_string();

                Ok(PodcastCategory::new(category, Some(subcategory)))
            }
        } else {
            Ok(PodcastCategory::new(string.to_string(), None))
        }
    }
}

impl PodcastDefaultChains {
    pub fn merge(
        &self,
        defaults: &PodcastDefaults,
        origin: &Origin
    ) -> PodcastDefaultChains {
        PodcastDefaultChains {
            categories: self.categories.merge(&defaults.categories, origin),
            explicit: self.explicit.merge(&defaults.explicit, origin)
        }
    }

    pub fn new() -> PodcastDefaultChains {
        PodcastDefaultChains {
            categories: DefaultChain::new(),
            explicit: DefaultChain::new()
        }
    }

    pub fn push_defaults(
        &mut self,
        defaults: &PodcastDefaults,
        origin: &Origin
    ) {
        self.categories.push(&defaults.categories, origin);
        self.explicit.push(&defaults.explicit, origin);
    }
}

impl PodcastDefaults {
    pub const ALLOWED_KEYS: &[&str] = &[
        "podcast.categories",
        "podcast.explicit"
    ];

    pub fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.categories.collect_errors(errors, source_path);
        self.explicit.collect_errors(errors, source_path);
    }

    pub fn count_errors(&self, count: &mut usize) {
        self.categories.count_errors(count);
        self.explicit.count_errors(count);
    }

    pub fn emit(&self, emitter: &mut Emitter) {
        self.categories.emit(emitter);
        self.explicit.emit(emitter);
    }

    pub fn from_manifest(
        &mut self,
        element: &dyn RootElement,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "podcast.categories" => self.categories.from_manifest(element),
            "podcast.explicit" => self.explicit.from_manifest(element),
            _ => {
                let error = UnrecognizedOptionError::bad_key(PodcastDefaults::ALLOWED_KEYS);
                return Err(error);
            }
        }

        Ok(())
    }

    pub fn new(scope: Scope) -> PodcastDefaults {
        PodcastDefaults {
            categories: Setting::new("podcast.categories", scope),
            explicit: Setting::new("podcast.explicit", scope)
        }
    }
}

impl PodcastOptions {
    pub const ALLOWED_KEYS: &[&str] = &[
        "podcast.categories",
        "podcast.explicit"
    ];

    pub fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.categories.collect_errors(errors, source_path);
        self.explicit.collect_errors(errors, source_path);
    }

    pub fn count_errors(&self, count: &mut usize) {
        self.categories.count_errors(count);
        self.explicit.count_errors(count);
    }

    pub fn emit(
        &self,
        emitter: &mut Emitter
    ) {
        self.categories.emit(emitter);
        self.explicit.emit(emitter);
    }

    pub fn from_manifest(
        &mut self,
        element: &dyn RootElement,
        explicit_scope: bool,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "podcast.categories" => self.categories.from_manifest(element, explicit_scope),
            "podcast.explicit" => self.explicit.from_manifest(element, explicit_scope),
            _ => {
                let error = UnrecognizedOptionError::bad_key(PodcastOptions::ALLOWED_KEYS);
                return Err(error);
            }
        }

        Ok(())
    }

    pub fn new(scope: Scope) -> PodcastOptions {
        PodcastOptions {
            categories: Setting::new("podcast.categories", scope),
            explicit: Setting::new("podcast.explicit", scope)
        }
    }
}

pub fn apple_podcasts_endorsed_category(
    category: &str,
    subcategory: Option<&str>
) -> Result<(), &'static str> {
    for apple_category in &*APPLE_PODCASTS_CATEGORIES {
        if category == apple_category.label {
            if let Some(subcategory) = subcategory {
                if apple_category.subcategories
                    .iter()
                    .any(|apple_subcategory| subcategory == *apple_subcategory)
                {
                    return Ok(());
                }

                return Err("Subcategory not recognized")
            }
        }
    }

    return Err("Top level category not recognized");
}

static APPLE_PODCASTS_CATEGORIES: LazyLock<Vec<ApplePodcastsCategory>> = LazyLock::new(|| {
    vec![
        ApplePodcastsCategory {
            label: "Arts",
            subcategories: vec![
                "Books",
                "Design",
                "Fashion & Beauty",
                "Food",
                "Performing Arts",
                "Visual Arts"
            ]
        },
        ApplePodcastsCategory {
            label: "Business",
            subcategories: vec![
                "Careers",
                "Entrepreneurship",
                "Investing",
                "Management",
                "Marketing",
                "Non-Profit"
            ]
        },
        ApplePodcastsCategory {
            label: "Comedy",
            subcategories: vec![
                "Comedy Interviews",
                "Improv",
                "Stand-Up"
            ]
        },
        ApplePodcastsCategory {
            label: "Education",
            subcategories: vec![
                "Courses",
                "How To",
                "Language Learning",
                "Self-Improvement"
            ]
        },
        ApplePodcastsCategory {
            label: "Fiction",
            subcategories: vec![
                "Comedy Fiction",
                "Drama",
                "Science Fiction"
            ]
        },
        ApplePodcastsCategory {
            label: "Government",
            subcategories: vec![]
        },
        ApplePodcastsCategory {
            label: "History",
            subcategories: vec![]
        },
        ApplePodcastsCategory {
            label: "Health & Fitness",
            subcategories: vec![
                "Alternative Health",
                "Fitness",
                "Medicine",
                "Mental Health",
                "Nutrition",
                "Sexuality"
            ]
        },
        ApplePodcastsCategory {
            label: "Kids & Family",
            subcategories: vec![
                "Education for Kids",
                "Parenting",
                "Parenting",
                "Pets & Animals",
                "Stories for Kids"
            ]
        },
        ApplePodcastsCategory {
            label: "Leisure",
            subcategories: vec![
                "Animation & Manga",
                "Automotive",
                "Aviation",
                "Crafts",
                "Games",
                "Hobbies",
                "Home & Garden",
                "Video Games"
            ]
        },
        ApplePodcastsCategory {
            label: "Music",
            subcategories: vec![
                "Music Commentary",
                "Music History",
                "Music Interviews"
            ]
        },
        ApplePodcastsCategory {
            label: "News",
            subcategories: vec![
                "Business News",
                "Daily News",
                "Entertainment News",
                "News Commentary",
                "Politics",
                "Sports News",
                "Tech News"
            ]
        },
        ApplePodcastsCategory {
            label: "Religion & Spirituality",
            subcategories: vec![
                "Buddhism",
                "Christianity",
                "Hinduism",
                "Islam",
                "Judaism",
                "Religion",
                "Spirituality"
            ]
        },
        ApplePodcastsCategory {
            label: "Science",
            subcategories: vec![
                "Astronomy",
                "Chemistry",
                "Earth Sciences",
                "Life Sciences",
                "Mathematics",
                "Natural Sciences",
                "Nature",
                "Physics",
                "Social Sciences"
            ]
        },
        ApplePodcastsCategory {
            label: "Society & Culture",
            subcategories: vec![
                "Documentary",
                "Personal Journals",
                "Philosophy",
                "Places & Travel",
                "Relationships"
            ]
        },
        ApplePodcastsCategory {
            label: "Sports",
            subcategories: vec![
                "Baseball",
                "Basketball",
                "Cricket",
                "Fantasy Sports",
                "Football",
                "Golf",
                "Hockey",
                "Rugby",
                "Running",
                "Soccer",
                "Swimming",
                "Tennis",
                "Volleyball",
                "Wilderness",
                "Wrestling"
            ]
        },
        ApplePodcastsCategory {
            label: "Technology",
            subcategories: vec![]
        },
        ApplePodcastsCategory {
            label: "True Crime",
            subcategories: vec![]
        },
        ApplePodcastsCategory {
            label: "TV & Film",
            subcategories: vec![
                "After Shows",
                "Film History",
                "Film Interviews",
                "Film Reviews",
                "TV Reviews"
            ]
        }
    ]
});

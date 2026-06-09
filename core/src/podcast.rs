// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::LazyLock;

use serde_derive::{Deserialize, Serialize};

mod podcast_defaults;
mod podcast_settings;

pub use podcast_defaults::{PodcastDefaultChains, PodcastDefaults};
pub use podcast_settings::PodcastSettings;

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

// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::LazyLock;

use serde_derive::{Deserialize, Serialize};

use crate::{
    Origin,
    Propagating,
    PropagatingIn,
    PropagatingInOut,
    PropagatingOut,
    PropagatingThrough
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
pub struct PodcastPropagating {
    pub categories: Propagating<Vec<PodcastCategory>>,
    pub explicit: Propagating<Option<bool>>
}

#[derive(Clone, Debug)]
pub struct PodcastPropagatingIn {
    pub categories: PropagatingIn<Vec<PodcastCategory>>,
    pub explicit: PropagatingIn<Option<bool>>
}

#[derive(Clone, Debug)]
pub struct PodcastPropagatingInOut {
    pub categories: PropagatingInOut<Vec<PodcastCategory>>,
    pub explicit: PropagatingInOut<Option<bool>>
}

#[derive(Clone, Debug)]
pub struct PodcastPropagatingOut {
    pub categories: PropagatingOut<Vec<PodcastCategory>>,
    pub explicit: PropagatingOut<Option<bool>>
}

#[derive(Clone, Debug)]
pub struct PodcastPropagatingThrough {
    pub categories: PropagatingThrough<Vec<PodcastCategory>>,
    pub explicit: PropagatingThrough<Option<bool>>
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

impl Into<PodcastPropagatingIn> for PodcastPropagating {
    fn into(self) -> PodcastPropagatingIn {
        PodcastPropagatingIn {
            categories: self.categories.into(),
            explicit: self.explicit.into()
        }
    }
}

impl Into<PodcastPropagatingInOut> for PodcastPropagating {
    fn into(self) -> PodcastPropagatingInOut {
        PodcastPropagatingInOut {
            categories: self.categories.into(),
            explicit: self.explicit.into()
        }
    }
}

impl Into<PodcastPropagatingThrough> for PodcastPropagating {
    fn into(self) -> PodcastPropagatingThrough {
        PodcastPropagatingThrough {
            categories: self.categories.into(),
            explicit: self.explicit.into()
        }
    }
}

impl PodcastPropagatingInOut {
    pub fn propagate(&self, origin: &Origin) -> PodcastPropagating {
        PodcastPropagating {
            categories: self.categories.propagate(origin),
            explicit: self.explicit.propagate(origin)
        }
    }
}

impl PodcastPropagatingOut {
    pub fn new() -> PodcastPropagatingOut {
        PodcastPropagatingOut {
            categories: PropagatingOut::new(Vec::new()),
            explicit: PropagatingOut::new(None)
        }
    }

    pub fn propagate(&self) -> PodcastPropagating {
        PodcastPropagating {
            categories: self.categories.propagate(),
            explicit: self.explicit.propagate()
        }
    }
}

impl PodcastPropagatingThrough {
    pub fn propagate(&self, origin: &Origin) -> PodcastPropagating {
        PodcastPropagating {
            categories: self.categories.propagate(origin),
            explicit: self.explicit.propagate(origin)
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
